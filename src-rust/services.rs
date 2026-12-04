use crate::{
    domain::{ComicEntry, ComicInfo, natural_cmp},
    settings::Settings,
};
use anyhow::{Context, Result, anyhow};
use quick_xml::{
    Reader, Writer,
    events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event},
};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    hash::{Hash, Hasher},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use walkdir::WalkDir;
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

pub const COMPRESSION_EXTENSIONS: &[&str] = &[".zip", ".cbz"];
const COMIC_INFO_NAME: &str = "ComicInfo.xml";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WriteMode {
    MetadataOnly,
    ConvertToCbz,
}

#[derive(Clone, Debug)]
pub struct WriteOutcome {
    pub comic_path: String,
    pub full_path: PathBuf,
    pub comic_info_path: Option<String>,
}

fn is_image(path: &Path, image_exts: &[String]) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase();
    image_exts.iter().any(|ext| name.ends_with(ext))
}

fn is_compressed(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase();
    COMPRESSION_EXTENSIONS.iter().any(|ext| name.ends_with(ext))
}

fn is_comic_info(name: &str) -> bool {
    name.eq_ignore_ascii_case(COMIC_INFO_NAME)
}

pub fn scan_library(root: &Path, settings: &Settings, cache_dir: &Path) -> Result<Vec<ComicEntry>> {
    if !root.is_dir() {
        return Ok(Vec::new());
    }
    let image_exts = settings.image_exts_normalized();
    let allowed = settings.allowed_files();
    let preview_dir = cache_dir.join("previews");
    let mut entries = Vec::new();

    for candidate in WalkDir::new(root)
        .min_depth(0)
        .max_depth(64)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_dir())
        .filter(|entry| {
            !entry
                .path()
                .components()
                .any(|component| component.as_os_str() == ".onee-meta")
        })
    {
        let path = candidate.path();
        let mut files = Vec::new();
        let mut has_subdir = false;
        let read_dir = match fs::read_dir(path) {
            Ok(read_dir) => read_dir,
            Err(_) => continue,
        };
        for child in read_dir.filter_map(Result::ok) {
            match child.file_type() {
                Ok(kind) if kind.is_dir() => has_subdir = true,
                Ok(kind) if kind.is_file() => files.push(child.path()),
                _ => {}
            }
        }
        files.sort_by_key(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_lowercase()
        });

        let mut image_count = 0usize;
        let mut folder_is_comic = !has_subdir;
        for file in &files {
            let name = file
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if is_compressed(file) {
                if let Ok(entry) = load_compressed(root, file, &image_exts, &preview_dir) {
                    entries.push(entry);
                }
                folder_is_comic = false;
            } else if is_image(file, &image_exts) {
                image_count += 1;
            } else if is_comic_info(name) {
                // Metadata is allowed anywhere in a comic folder.
            } else if allowed.iter().any(|allowed| allowed == name) {
                // Explicitly allowed sidecar file.
            } else {
                folder_is_comic = false;
            }
        }

        if folder_is_comic && image_count > 0 {
            if let Ok(entry) = load_folder(root, path, image_count, &image_exts) {
                entries.push(entry);
            }
        }
    }

    entries.sort_by(|left, right| natural_cmp(&left.comic_path, &right.comic_path));
    Ok(entries)
}

fn load_folder(
    root: &Path,
    path: &Path,
    image_count: usize,
    image_exts: &[String],
) -> Result<ComicEntry> {
    let comic_info = path.join(COMIC_INFO_NAME);
    let metadata = if comic_info.exists() {
        read_comic_info(&comic_info)?
    } else {
        ComicInfo::default()
    };
    let first_image = first_folder_image(path, image_exts)?;
    let rel = relative_string(root, path);
    Ok(ComicEntry {
        id: stable_id(path),
        comic_path: rel,
        full_path: path.to_path_buf(),
        is_compressed: false,
        comic_info_path: comic_info.exists().then(|| COMIC_INFO_NAME.to_owned()),
        metadata,
        image_count,
        first_image,
    })
}

fn first_folder_image(path: &Path, image_exts: &[String]) -> Result<Option<PathBuf>> {
    let mut images: Vec<PathBuf> = fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_lowercase();
            image_exts.iter().any(|ext| name.ends_with(ext))
        })
        .collect();
    images.sort_by_key(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_lowercase()
    });
    Ok(images.into_iter().next())
}

fn load_compressed(
    root: &Path,
    path: &Path,
    image_exts: &[String],
    preview_dir: &Path,
) -> Result<ComicEntry> {
    let file =
        File::open(path).with_context(|| format!("cannot open archive {}", path.display()))?;
    let mut archive =
        ZipArchive::new(file).with_context(|| format!("invalid archive {}", path.display()))?;
    let mut names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    names.sort_by_key(|name| name.to_lowercase());

    let comic_info_name = names.iter().find(|name| is_comic_info(name)).cloned();
    let metadata = if let Some(name) = &comic_info_name {
        let mut data = Vec::new();
        if let Ok(mut entry) = archive.by_name(name) {
            entry.read_to_end(&mut data).ok();
        }
        parse_comic_info(&data)
    } else {
        ComicInfo::default()
    };

    let image_name = names.iter().find(|name| {
        let lower = name.to_lowercase();
        image_exts.iter().any(|ext| lower.ends_with(ext))
    });
    let image_count = names
        .iter()
        .filter(|name| {
            let lower = name.to_lowercase();
            image_exts.iter().any(|ext| lower.ends_with(ext))
        })
        .count();

    let first_image = if let Some(name) = image_name {
        let mut data = Vec::new();
        if let Ok(mut entry) = archive.by_name(name) {
            entry.read_to_end(&mut data).ok();
        }
        if data.is_empty() {
            None
        } else {
            fs::create_dir_all(preview_dir).ok();
            let extension = Path::new(name)
                .extension()
                .map(|ext| format!(".{}", ext.to_string_lossy()))
                .unwrap_or_default();
            let preview = preview_dir.join(format!("{}{}", stable_id(path), extension));
            fs::write(&preview, data).ok();
            Some(preview)
        }
    } else {
        None
    };

    let rel = relative_string(root, path);
    Ok(ComicEntry {
        id: stable_id(path),
        comic_path: rel,
        full_path: path.to_path_buf(),
        is_compressed: true,
        comic_info_path: comic_info_name,
        metadata,
        image_count,
        first_image,
    })
}

pub fn read_comic_info(path: &Path) -> Result<ComicInfo> {
    if !path.exists() {
        return Ok(ComicInfo::default());
    }
    let data = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
    Ok(parse_comic_info(&data))
}

/// Parse a ComicInfo document. Invalid XML deliberately yields an empty model,
/// matching the Python implementation's forgiving reader.
pub fn parse_comic_info(data: &[u8]) -> ComicInfo {
    let text = String::from_utf8_lossy(data);
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(false);
    let mut info = ComicInfo::default();
    let mut in_root = false;
    let mut current: Option<(String, String, String)> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                collect_namespaces(event.attributes().flatten(), &mut info.nsmap);
                if !in_root {
                    in_root = true;
                } else if current.is_none() {
                    current = Some(empty_field(event.name().as_ref()));
                }
            }
            Ok(Event::Empty(event)) => {
                collect_namespaces(event.attributes().flatten(), &mut info.nsmap);
                if in_root && current.is_none() {
                    let (prefix, tag, _) = empty_field(event.name().as_ref());
                    insert_field(&mut info.fields, prefix, tag, String::new());
                }
            }
            Ok(Event::Text(event)) => {
                if let Some((_, _, value)) = current.as_mut() {
                    if let Ok(decoded) = event.decode() {
                        if let Ok(unescaped) = quick_xml::escape::unescape(&decoded) {
                            value.push_str(unescaped.as_ref());
                        }
                    }
                }
            }
            Ok(Event::GeneralRef(event)) => {
                if let Some((_, _, value)) = current.as_mut() {
                    if let Ok(Some(character)) = event.resolve_char_ref() {
                        value.push(character);
                    } else if let Ok(name) = event.decode() {
                        value.push_str(match name.as_ref() {
                            "amp" => "&",
                            "lt" => "<",
                            "gt" => ">",
                            "quot" => "\"",
                            "apos" => "'",
                            _ => "",
                        });
                    }
                }
            }
            Ok(Event::End(_)) => {
                if let Some((prefix, tag, value)) = current.take() {
                    insert_field(&mut info.fields, prefix, tag, value.trim().to_owned());
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return ComicInfo::default(),
            _ => {}
        }
    }

    info
}

fn empty_field(name: &[u8]) -> (String, String, String) {
    let name = String::from_utf8_lossy(name);
    let (prefix, tag) = name
        .split_once(':')
        .map(|(prefix, tag)| (prefix.to_owned(), tag.to_owned()))
        .unwrap_or_else(|| ("base".to_owned(), name.to_string()));
    (prefix, tag, String::new())
}

fn insert_field(
    fields: &mut BTreeMap<String, BTreeMap<String, String>>,
    prefix: String,
    tag: String,
    value: String,
) {
    fields.entry(prefix).or_default().insert(tag, value);
}

fn collect_namespaces<'a>(
    attributes: impl Iterator<Item = quick_xml::events::attributes::Attribute<'a>>,
    nsmap: &mut BTreeMap<String, String>,
) {
    for attribute in attributes {
        let key = String::from_utf8_lossy(attribute.key.as_ref());
        let Some(prefix) = key.strip_prefix("xmlns") else {
            continue;
        };
        let prefix = prefix.strip_prefix(':').unwrap_or(prefix);
        if let Ok(value) = attribute.unescape_value() {
            nsmap.insert(prefix.to_owned(), value.into_owned());
        }
    }
}

pub fn write_comic_info(info: &ComicInfo) -> Result<Vec<u8>> {
    let mut writer = Writer::new_with_indent(Vec::new(), b' ', 2);
    writer.write_event(Event::Decl(BytesDecl::new("1.0", Some("utf-8"), None)))?;

    let mut root = BytesStart::new("ComicInfo");
    for (prefix, uri) in &info.nsmap {
        if prefix == "base" || uri.is_empty() {
            continue;
        }
        if prefix.is_empty() {
            root.push_attribute(("xmlns", uri.as_str()));
        } else {
            root.push_attribute((format!("xmlns:{prefix}").as_str(), uri.as_str()));
        }
    }
    writer.write_event(Event::Start(root))?;

    for (namespace, fields) in &info.fields {
        for (tag, value) in fields {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            let name = if namespace == "base" || namespace.is_empty() {
                tag.clone()
            } else {
                format!("{namespace}:{tag}")
            };
            writer.write_event(Event::Start(BytesStart::new(name.as_str())))?;
            writer.write_event(Event::Text(BytesText::new(value)))?;
            writer.write_event(Event::End(BytesEnd::new(name.as_str())))?;
        }
    }
    writer.write_event(Event::End(BytesEnd::new("ComicInfo")))?;
    Ok(writer.into_inner())
}

/// Update metadata in place without changing the comic's container format.
///
/// Folders keep their `ComicInfo.xml`; `.zip` and `.cbz` files are rewritten
/// with the same extension. This is the default v3 save behavior.
pub fn write_metadata_in_place(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    if entry.full_path.is_dir() {
        write_folder_metadata_in_place(root, entry)
    } else if is_compressed(&entry.full_path) {
        write_archive_metadata_in_place(root, entry)
    } else {
        Err(anyhow!(
            "unsupported comic path {}",
            entry.full_path.display()
        ))
    }
}

fn write_folder_metadata_in_place(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    let target = entry.full_path.join(COMIC_INFO_NAME);
    let data = write_comic_info(&entry.metadata)?;
    write_file_atomic(&target, &data)?;
    Ok(WriteOutcome {
        comic_path: relative_string(root, &entry.full_path),
        full_path: entry.full_path.clone(),
        comic_info_path: Some(COMIC_INFO_NAME.to_owned()),
    })
}

fn write_archive_metadata_in_place(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    let source_path = &entry.full_path;
    let parent = source_path
        .parent()
        .ok_or_else(|| anyhow!("comic archive has no parent"))?;
    let file_name = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("comic.cbz");
    let temp = parent.join(format!(".{file_name}.onee-meta.tmp"));
    let comic_info_name = entry
        .comic_info_path
        .clone()
        .unwrap_or_else(|| COMIC_INFO_NAME.to_owned());

    let result = (|| -> Result<()> {
        let metadata = write_comic_info(&entry.metadata)?;
        let file = File::create(&temp)?;
        let mut output = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        output.start_file(&comic_info_name, options)?;
        output.write_all(&metadata)?;

        let source = File::open(source_path)?;
        let mut archive = ZipArchive::new(source)?;
        for index in 0..archive.len() {
            let mut item = archive.by_index(index)?;
            let name = item.name().to_owned();
            if is_comic_info(&name) {
                continue;
            }
            if item.is_dir() {
                output.add_directory(name, options)?;
            } else {
                output.start_file(name, options)?;
                std::io::copy(&mut item, &mut output)?;
            }
        }
        output.finish()?;
        replace_file(&temp, source_path)?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }

    Ok(WriteOutcome {
        comic_path: relative_string(root, source_path),
        full_path: source_path.clone(),
        comic_info_path: Some(COMIC_INFO_NAME.to_owned()),
    })
}

/// Save a copy of the old metadata before a write.  The backup lives under the
/// library root so it survives an application restart.
pub fn backup_metadata(root: &Path, entry: &ComicEntry) -> Result<PathBuf> {
    let old = if entry.full_path.is_dir() {
        let path = entry.full_path.join(COMIC_INFO_NAME);
        if path.exists() {
            fs::read(&path)?
        } else {
            write_comic_info(&ComicInfo::default())?
        }
    } else if let Some(name) = &entry.comic_info_path {
        let file = File::open(&entry.full_path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut data = Vec::new();
        if let Ok(mut item) = archive.by_name(name) {
            item.read_to_end(&mut data)?;
        }
        if data.is_empty() {
            write_comic_info(&ComicInfo::default())?
        } else {
            data
        }
    } else {
        write_comic_info(&ComicInfo::default())?
    };

    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let dir = root
        .join(".onee-meta")
        .join("backups")
        .join(stamp.to_string())
        .join(&entry.id);
    fs::create_dir_all(&dir)?;
    let path = dir.join(COMIC_INFO_NAME);
    fs::write(&path, old)?;
    Ok(path)
}

fn write_file_atomic(target: &Path, data: &[u8]) -> Result<()> {
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("ComicInfo.xml");
    let temp = target.with_file_name(format!(".{file_name}.tmp"));
    fs::write(&temp, data)?;
    if let Err(error) = replace_file(&temp, target) {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    Ok(())
}

fn replace_file(temp: &Path, target: &Path) -> Result<()> {
    let file_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("onee-meta");
    let backup = target.with_file_name(format!(".{file_name}.onee-meta.bak"));
    let _ = fs::remove_file(&backup);
    if target.exists() {
        fs::rename(target, &backup)
            .with_context(|| format!("cannot stage {}", target.display()))?;
    }
    match fs::rename(temp, target) {
        Ok(()) => {
            let _ = fs::remove_file(&backup);
            Ok(())
        }
        Err(error) => {
            let _ = fs::rename(&backup, target);
            Err(error).with_context(|| format!("cannot replace {}", target.display()))
        }
    }
}

/// Explicitly convert a folder/archive into a `.cbz`. This is never the
/// default metadata save path in v3.
pub fn convert_to_cbz(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    if entry.full_path.is_dir() {
        write_folder_as_cbz(root, entry)
    } else if is_compressed(&entry.full_path) {
        write_zip_as_cbz(root, entry)
    } else {
        Err(anyhow!(
            "unsupported comic path {}",
            entry.full_path.display()
        ))
    }
}

/// Legacy name retained for callers that still expect the old conversion
/// behavior. New code should call [`convert_to_cbz`] explicitly.
pub fn write_comic(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    convert_to_cbz(root, entry)
}

fn write_folder_as_cbz(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    let folder = &entry.full_path;
    let parent = folder
        .parent()
        .ok_or_else(|| anyhow!("comic folder has no parent"))?;
    let temp = parent.join(format!(
        "{}.tmp",
        folder
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("comic")
    ));
    let output = PathBuf::from(format!("{}.cbz", folder.display()));
    let result = (|| -> Result<()> {
        let metadata = write_comic_info(&entry.metadata)?;
        let file =
            File::create(&temp).with_context(|| format!("cannot create {}", temp.display()))?;
        let mut zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zip.start_file(COMIC_INFO_NAME, options)?;
        zip.write_all(&metadata)?;

        for item in WalkDir::new(folder).into_iter().filter_map(Result::ok) {
            if !item.file_type().is_file() {
                continue;
            }
            let name = item.file_name().to_string_lossy();
            if is_comic_info(&name) {
                continue;
            }
            let rel = item.path().strip_prefix(folder).unwrap_or(item.path());
            let archive_name = rel.to_string_lossy().replace('\\', "/");
            zip.start_file(archive_name, options)?;
            let mut source = File::open(item.path())?;
            std::io::copy(&mut source, &mut zip)?;
        }
        zip.finish()?;
        fs::remove_dir_all(folder)
            .with_context(|| format!("cannot remove {}", folder.display()))?;
        if output.exists() {
            fs::remove_file(&output)?;
        }
        fs::rename(&temp, &output)
            .with_context(|| format!("cannot rename {}", output.display()))?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }
    Ok(WriteOutcome {
        comic_path: relative_string(root, &output),
        full_path: output,
        comic_info_path: Some(COMIC_INFO_NAME.to_owned()),
    })
}

fn write_zip_as_cbz(root: &Path, entry: &ComicEntry) -> Result<WriteOutcome> {
    let source_path = &entry.full_path;
    let parent = source_path
        .parent()
        .ok_or_else(|| anyhow!("comic archive has no parent"))?;
    let temp = parent.join(format!(
        "{}.tmp",
        source_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("comic")
    ));
    let stem = source_path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("comic");
    let output = parent.join(format!("{stem}.cbz"));
    let comic_info_name = entry
        .comic_info_path
        .clone()
        .unwrap_or_else(|| COMIC_INFO_NAME.to_owned());

    let result = (|| -> Result<()> {
        let metadata = write_comic_info(&entry.metadata)?;
        let file = File::create(&temp)?;
        let mut output_zip = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        output_zip.start_file(comic_info_name, options)?;
        output_zip.write_all(&metadata)?;

        let source = File::open(source_path)?;
        let mut source_zip = ZipArchive::new(source)?;
        for index in 0..source_zip.len() {
            let mut item = source_zip.by_index(index)?;
            let name = item.name().to_owned();
            if is_comic_info(&name) {
                continue;
            }
            if item.is_dir() {
                output_zip.add_directory(name, options)?;
            } else {
                output_zip.start_file(name, options)?;
                std::io::copy(&mut item, &mut output_zip)?;
            }
        }
        output_zip.finish()?;
        fs::remove_file(source_path)
            .with_context(|| format!("cannot remove {}", source_path.display()))?;
        if output != *source_path && output.exists() {
            fs::remove_file(&output)?;
        }
        fs::rename(&temp, &output)
            .with_context(|| format!("cannot rename {}", output.display()))?;
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }

    Ok(WriteOutcome {
        comic_path: relative_string(root, &output),
        full_path: output,
        comic_info_path: Some(COMIC_INFO_NAME.to_owned()),
    })
}

pub fn page_names(entry: &ComicEntry, image_exts: &[String]) -> Result<Vec<String>> {
    if entry.is_compressed {
        let archive = ZipArchive::new(File::open(&entry.full_path)?)?;
        let mut names: Vec<String> = archive
            .file_names()
            .filter(|name| {
                !name.starts_with("__MACOSX")
                    && !name.starts_with('.')
                    && image_exts
                        .iter()
                        .any(|ext| name.to_lowercase().ends_with(ext))
            })
            .map(str::to_owned)
            .collect();
        names.sort();
        Ok(names)
    } else {
        let mut names: Vec<String> = fs::read_dir(&entry.full_path)?
            .filter_map(Result::ok)
            .filter(|item| {
                let name = item.file_name().to_string_lossy().to_lowercase();
                image_exts.iter().any(|ext| name.ends_with(ext))
            })
            .map(|item| item.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        Ok(names)
    }
}

pub fn extract_page(entry: &ComicEntry, page: &str, cache_dir: &Path) -> Result<PathBuf> {
    if !entry.is_compressed {
        return Ok(entry.full_path.join(page));
    }
    fs::create_dir_all(cache_dir)?;
    let extension = Path::new(page)
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    let target = cache_dir.join(format!(
        "{}-{}{}",
        entry.id,
        stable_id(Path::new(page)),
        extension
    ));
    if target.exists() {
        return Ok(target);
    }
    let file = File::open(&entry.full_path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut source = archive.by_name(page)?;
    let mut data = Vec::new();
    source.read_to_end(&mut data)?;
    fs::write(&target, data)?;
    Ok(target)
}

fn relative_string(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

fn stable_id(path: &Path) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    path.to_string_lossy().to_lowercase().hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tempdir() -> tempfile::TempDir {
        fs::create_dir_all("target").ok();
        tempfile::Builder::new()
            .prefix("onee-test-")
            .tempdir_in("target")
            .unwrap()
    }

    #[test]
    fn round_trips_metadata_and_namespaces() {
        let mut info = ComicInfo::default();
        info.nsmap
            .insert("".into(), "https://example.com/comic".into());
        info.nsmap
            .insert("x".into(), "https://example.com/x".into());
        info.set("Title", "測試 & <作品>");
        info.fields
            .entry("x".into())
            .or_default()
            .insert("Custom".into(), "值".into());
        let xml = write_comic_info(&info).unwrap();
        let restored = parse_comic_info(&xml);
        assert_eq!(restored.get("Title"), "測試 & <作品>");
        assert_eq!(restored.fields["x"]["Custom"], "值");
        assert_eq!(restored.nsmap["x"], "https://example.com/x");
    }

    #[test]
    fn scans_folder_and_archive() {
        let root = tempdir();
        let cache = tempdir();
        let folder = root.path().join("folder-comic");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("001.jpg"), b"not an image").unwrap();
        let mut info = ComicInfo::default();
        info.set("Title", "Folder Comic");
        fs::write(
            folder.join("ComicInfo.xml"),
            write_comic_info(&info).unwrap(),
        )
        .unwrap();

        let archive_path = root.path().join("archive.cbz");
        {
            let file = File::create(&archive_path).unwrap();
            let mut zip = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            zip.start_file("001.png", options).unwrap();
            zip.write_all(b"not an image").unwrap();
            zip.finish().unwrap();
        }

        let settings = Settings::default();
        let entries = scan_library(root.path(), &settings, cache.path()).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries
                .iter()
                .find(|e| !e.is_compressed)
                .unwrap()
                .metadata
                .get("Title"),
            "Folder Comic"
        );
    }

    #[test]
    fn in_place_folder_write_keeps_folder_and_backs_up() {
        let root = tempdir();
        let folder = root.path().join("comic");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("001.jpg"), b"page").unwrap();
        let mut entry = ComicEntry {
            id: "folder-id".into(),
            comic_path: "comic".into(),
            full_path: folder.clone(),
            is_compressed: false,
            comic_info_path: None,
            metadata: ComicInfo::default(),
            image_count: 1,
            first_image: None,
        };
        entry.metadata.set("Title", "Before");
        write_metadata_in_place(root.path(), &entry).unwrap();
        let backup = backup_metadata(root.path(), &entry).unwrap();
        assert!(backup.exists());
        entry.metadata.set("Title", "After");
        let outcome = write_metadata_in_place(root.path(), &entry).unwrap();
        assert!(outcome.full_path.is_dir());
        assert!(folder.exists());
        assert_eq!(
            read_comic_info(&folder.join("ComicInfo.xml"))
                .unwrap()
                .title(),
            "After"
        );
    }

    #[test]
    fn in_place_archive_write_keeps_extension_and_entries() {
        let root = tempdir();
        let archive_path = root.path().join("book.zip");
        {
            let file = File::create(&archive_path).unwrap();
            let mut zip = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            zip.start_file("001.jpg", options).unwrap();
            zip.write_all(b"page").unwrap();
            zip.start_file("ComicInfo.xml", options).unwrap();
            zip.write_all(b"<ComicInfo><Title>Old</Title></ComicInfo>")
                .unwrap();
            zip.finish().unwrap();
        }
        let mut entry = ComicEntry {
            id: "zip-id".into(),
            comic_path: "book.zip".into(),
            full_path: archive_path.clone(),
            is_compressed: true,
            comic_info_path: Some("ComicInfo.xml".into()),
            metadata: ComicInfo::default(),
            image_count: 1,
            first_image: None,
        };
        entry.metadata.set("Title", "New");
        write_metadata_in_place(root.path(), &entry).unwrap();
        assert!(archive_path.exists());
        assert!(archive_path.with_extension("cbz").exists() == false);
        let file = File::open(&archive_path).unwrap();
        let mut zip = ZipArchive::new(file).unwrap();
        assert!(zip.by_name("001.jpg").is_ok());
        let mut xml = String::new();
        zip.by_name("ComicInfo.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        assert!(xml.contains("New"));
    }

    #[test]
    fn converts_folder_to_cbz() {
        let root = tempdir();
        let folder = root.path().join("comic");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("001.jpg"), b"page").unwrap();
        let entry = ComicEntry {
            id: "x".into(),
            comic_path: "comic".into(),
            full_path: folder.clone(),
            is_compressed: false,
            comic_info_path: None,
            metadata: ComicInfo::default(),
            image_count: 1,
            first_image: None,
        };
        let outcome = write_comic(root.path(), &entry).unwrap();
        assert!(outcome.full_path.exists());
        assert!(!folder.exists());
        assert!(outcome.comic_path.ends_with(".cbz"));
    }
}
