#![allow(clippy::needless_return)]
//! Read installed YAML files or, with include-zip, entries in the embedded archive.

use std::path::{Path, PathBuf};
use crate::errors::*;
use cfg_if::cfg_if;

cfg_if! {
    if #[cfg(any(target_family = "wasm", feature = "include-zip"))] {
        use std::cell::RefCell;
        use std::collections::HashSet;
        use std::io::{Cursor, Read};
        use std::sync::LazyLock;
        use zip::ZipArchive;

        /// Embedded ZIP with one entry per YAML file, e.g. Rules/Languages/en/definitions.yaml.
        pub static ZIPPED_RULE_FILES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/rules.zip"));

        // The build script generates this archive. Clones share its index but have independent cursors.
        static RULES: LazyLock<ZipArchive<Cursor<&[u8]>>> = LazyLock::new(|| {
            return ZipArchive::new(Cursor::new(ZIPPED_RULE_FILES)).expect("invalid embedded rules.zip");
        });

        // ZIP entries contain files only. Infer the directories once for preference lookups.
        static DIRECTORIES: LazyLock<HashSet<PathBuf>> = LazyLock::new(|| {
            let mut dirs = HashSet::new();
            for name in RULES.file_names() {
                let name = name.expect("invalid embedded rule path");
                for parent in Path::new(name.as_ref()).ancestors().skip(1) {
                    if parent.as_os_str().is_empty() || !dirs.insert(parent.to_path_buf()) {
                        break;
                    }
                }
            }
            return dirs;
        });

        fn canonicalize_path_separators(path: &Path) -> String {
            return path.to_str().unwrap_or_default().replace('\\', "/");
        }

        pub fn is_file_shim(path: &Path) -> bool {
            return RULES.index_for_name(&canonicalize_path_separators(path)).is_some();
        }

        pub fn is_dir_shim(path: &Path) -> bool {
            return DIRECTORIES.contains(Path::new(&canonicalize_path_separators(path)));
        }

        /// List matching files directly in this directory, excluding regional subdirectories.
        pub fn find_files_in_dir_that_ends_with_shim(dir: &Path, ending: &str) -> Vec<String> {
            let dir = canonicalize_path_separators(dir);
            let prefix = format!("{}/", dir.trim_end_matches('/'));
            let mut files = Vec::new();
            for name in RULES.file_names() {
                let name = name.expect("invalid embedded rule path");
                if let Some(file) = name.strip_prefix(&prefix)
                    && file.ends_with(ending) && !file.contains('/') {
                    files.push(file.to_string());
                }
            }
            return files;
        }

        pub fn find_all_dirs_shim(dir: &Path, found_dirs: &mut Vec<PathBuf>) {
            let dir = canonicalize_path_separators(dir);
            for path in DIRECTORIES.iter() {
                if path.starts_with(&dir) && !path.ends_with("SharedRules") {
                    found_dirs.push(path.clone());
                }
            }
        }

        pub fn canonicalize_shim(path: &Path) -> std::io::Result<PathBuf> {
            use std::ffi::OsStr;
            let dot_dot = OsStr::new("..");
            let mut result = PathBuf::new();
            for part in path.iter() {
                if dot_dot == part {
                    result.pop();
                } else {
                    result.push(part);
                }
            }
            return Ok(result);
        }
        
        /// Read the file at 'path' and return its contents as a String
        pub fn read_to_string_shim(path: &Path) -> Result<String> {
            let path = canonicalize_shim(path).unwrap();        // can't fail
            let file_name = canonicalize_path_separators(&path);
            // Is this the debugging override?
            if let Some(contents) = OVERRIDE_FILE_NAME.with(|override_name| {
                if file_name == override_name.borrow().as_str() {
                    // debug!("override read_to_string_shim: {}",file_name);
                    return OVERRIDE_FILE_CONTENTS.with(|contents| return Some(contents.borrow().clone()));
                } else {
                    return None;
                }
            }) {
                return Ok(contents);
            };

            let mut archive = RULES.clone();
            let mut file = archive.by_name(&file_name)
                .with_context(|| format!("could not open {file_name} in embedded rules.zip"))?;
            let mut contents = String::new();
            file.read_to_string(&mut contents)?;
            return Ok(contents);
        }

        thread_local! {
            // For debugging rules files (mainly nav file) via MathCATDemo
            static OVERRIDE_FILE_NAME: RefCell<String> = RefCell::new("".to_string());
            static OVERRIDE_FILE_CONTENTS: RefCell<String> = RefCell::new("".to_string());
        }
        pub fn override_file_for_debugging_rules(file_name: &str, file_contents: &str) {
            // file_name should be path name starting at Rules dir: e.g, "Rules/en/navigate.yaml"
            OVERRIDE_FILE_NAME.with(|name| *name.borrow_mut() = canonicalize_path_separators(Path::new(file_name)));
            OVERRIDE_FILE_CONTENTS.with(|contents| *contents.borrow_mut() = file_contents.to_string());
            crate::interface::set_rules_dir("Rules").unwrap();       // force reinitialization after the change
        }
    } else {
        use std::collections::{HashMap, HashSet};
        use std::sync::RwLock;

        static IN_MEMORY_FILES: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);
        static IN_MEMORY_DIRS: RwLock<Option<HashSet<String>>> = RwLock::new(None);

        pub fn add_in_memory_file(path: &str, content: &str) {
            {
                let mut files = IN_MEMORY_FILES.write().unwrap();
                files.get_or_insert_with(HashMap::new).insert(get_in_memory_key(Path::new(path)), content.to_string());
            }

            let path_obj = Path::new(path);
            {
                let mut dirs = IN_MEMORY_DIRS.write().unwrap();
                let dirs = dirs.get_or_insert_with(HashSet::new);
                for parent in path_obj.ancestors().skip(1) {
                    let parent_str = get_in_memory_key(parent);
                    if !parent_str.is_empty() {
                        dirs.insert(parent_str);
                    }
                }
            }
        }

        pub fn canonicalize_shim(path: &Path) -> std::io::Result<PathBuf> {
            use std::ffi::OsStr;
            let dot = OsStr::new(".");
            let dot_dot = OsStr::new("..");
            let mut result = PathBuf::new();
            for part in path.iter() {
                if dot == part {
                    continue;
                } else if dot_dot == part {
                    result.pop();
                } else {
                    result.push(part);
                }
            }
            return Ok(result);
        }

        fn get_in_memory_key(path: &Path) -> String {
            canonicalize_shim(path).unwrap_or_else(|_| path.to_path_buf()).to_str().unwrap_or_default().to_string()
        }

        pub fn is_file_shim(path: &Path) -> bool {
            if IN_MEMORY_FILES.read().unwrap().as_ref().is_some_and(|f| f.contains_key(&get_in_memory_key(path))) {
                return true;
            }
            return path.is_file();
        }
        
        pub fn is_dir_shim(path: &Path) -> bool {
            if IN_MEMORY_DIRS.read().unwrap().as_ref().is_some_and(|d| d.contains(&get_in_memory_key(path))) {
                return true;
            }
            return path.is_dir();
        }
        
        pub fn find_files_in_dir_that_ends_with_shim(dir: &Path, ending: &str) ->  Vec<String> {
            // keys are canonical (no trailing separator), so comparing parents matches only direct children
            let dir_key = get_in_memory_key(dir);
            let dir_path = Path::new(&dir_key);
            let mut answer = Vec::new();
            if let Some(files) = IN_MEMORY_FILES.read().unwrap().as_ref() {
                for file_name in files.keys() {
                    let file_path = Path::new(file_name);
                    if file_path.parent() == Some(dir_path) && file_name.ends_with(ending) {
                        let name = file_path.file_name().unwrap_or_default().to_str().unwrap_or_default();
                        answer.push(name.to_string());
                    }
                }
            }
            if !answer.is_empty() {
                return answer;
            }

            match dir.read_dir() {
                Err(_) => return vec![],    // empty
                Ok(read_dir) => {
                    let mut answer = Vec::new();
                    for dir_entry in read_dir.flatten() {
                        let file_name = dir_entry.file_name();
                        let file_name = file_name.to_string_lossy().to_string();
                        if file_name.ends_with(ending) {
                            // this could be (e.g.) xxx_Rules.yaml or it could be subdir/xxx_Rules.yaml
                            let file_name = file_name.split_once(std::path::MAIN_SEPARATOR).map(|(_, after)| after).unwrap_or(&file_name);
                            answer.push( file_name.to_string() );
                        }
                    }
                    return answer;
                }
            }
        }

        pub fn find_all_dirs_shim(dir: &Path, found_dirs: &mut Vec<PathBuf>) {
            let Ok(entries) = dir.read_dir() else { return; };
            let mut has_rules = false;
            let start = found_dirs.len();
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if !path.ends_with("SharedRules") {
                        find_all_dirs_shim(&path, found_dirs);
                    }
                } else if !has_rules {
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    has_rules = name.starts_with("unicode") || name.starts_with("definitions") || name.ends_with("_Rules.yaml");
                }
            }
            // A language such as zh may have rules only in its regional subdirectories.
            if has_rules || found_dirs.len() > start {
                found_dirs.push(dir.to_path_buf());
            }
        }

        pub fn read_to_string_shim(path: &Path) -> Result<String> {
            if let Some(content) = IN_MEMORY_FILES.read().unwrap().as_ref().and_then(|f| f.get(&get_in_memory_key(path)).cloned()) {
                return Ok(content);
            }

            log::debug!("Reading file '{}'", path.display());
            return std::fs::read_to_string(path)
                .with_context(|| format!("Read error while trying to read {}", path.display()));
        }
    }
}

/// compare with config at the top of the file
#[cfg(all(test, feature = "include-zip"))]
mod embedded_tests {
    use super::*;

    /// Even a minimal build embeds English fallback rules as directly readable YAML.
    #[test]
    fn embedded_rules_are_flat() {
        let en = Path::new("Rules/Languages/en");
        let file = en.join("ClearSpeak_Rules.yaml");
        assert!(!read_to_string_shim(&file).unwrap().is_empty());              // Read English fallback rules without prior setup.
        assert!(is_file_shim(&file));                                          // Recognize the YAML path as a file.
        assert!(is_dir_shim(en));                                              // Infer the English directory from its files.
        assert!(!is_file_shim(&en.join("en.zip")));                            // Ensure the old nested archive is gone.
        assert!(!is_dir_shim(Path::new("Rules/Languages/zz")));                // Exclude the test-only language.
        assert!(find_files_in_dir_that_ends_with_shim(en, "_Rules.yaml")
            .iter().any(|name| name == "ClearSpeak_Rules.yaml"));              // Include ClearSpeak in the English style listing.
    }

    /// Regional styles should be listed only in their own directory.
    #[cfg(feature = "lang-zh")]
    #[test]
    fn embedded_regional_styles_are_scoped() {
        let zh = Path::new("Rules/Languages/zh");
        assert!(is_dir_shim(&zh.join("cn")));                                  // Recognize the regional directory.
        assert!(find_files_in_dir_that_ends_with_shim(zh, "_Rules.yaml")
            .iter().all(|name| !name.contains('/')));                          // Keep regional files out of the parent listing.
        assert!(!find_files_in_dir_that_ends_with_shim(&zh.join("cn"), "_Rules.yaml").is_empty()); // List regional styles in cn.
    }
}

#[cfg(all(test, not(any(target_family = "wasm", feature = "include-zip"))))]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::Builder;

    /// A language with only regional rules is discoverable before it has ever been used.
    #[test]
    fn regional_directories_are_discovered_without_loading_rules() {
        let temp = tempfile::tempdir().unwrap();
        let languages = temp.path().join("Languages");
        for region in ["zh/cn", "zh/tw"] {
            let dir = languages.join(region);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("unicode.yaml"), "").unwrap();
        }
        let mut found = Vec::new();
        find_all_dirs_shim(&languages, &mut found);
        found.sort();
        assert_eq!(found, [languages.clone(), languages.join("zh"), languages.join("zh/cn"), languages.join("zh/tw")]);
    }

    /// Verifies both `read_to_string_shim` outcomes in one test run:
    /// reading an existing file succeeds with exact contents, and reading a
    /// missing file returns an error.
    #[test]
    fn read_to_string_shim_reads_file_and_reports_missing_file() {
        let test_dir = Builder::new().prefix("mathcat-shim-read-").tempdir().unwrap();

        let existing_file = test_dir.path().join("sample.yaml");
        fs::write(&existing_file, "test-value").unwrap();

        assert_eq!("test-value", read_to_string_shim(&existing_file).unwrap());
        assert!(read_to_string_shim(&test_dir.path().join("does-not-exist.yaml")).is_err());
    }

    /// Listing a directory in the in-memory file system returns only its direct children. A file in a subdirectory
    /// (e.g., "zh/cn/Regional_Rules.yaml") or in a sibling directory that shares the name prefix ("zh-x") is not listed,
    /// and a trailing separator on the directory does not change the result.
    #[test]
    fn in_memory_listing_is_direct_children_only() {
        add_in_memory_file("virtual-listing/zh/ClearSpeak_Rules.yaml", "x: y");
        add_in_memory_file("virtual-listing/zh/cn/Regional_Rules.yaml", "x: y");
        add_in_memory_file("virtual-listing/zh-x/Sibling_Rules.yaml", "x: y");

        let found = find_files_in_dir_that_ends_with_shim(Path::new("virtual-listing/zh"), "_Rules.yaml");
        assert_eq!(found, vec!["ClearSpeak_Rules.yaml".to_string()]);

        let found_with_separator = find_files_in_dir_that_ends_with_shim(Path::new("virtual-listing/zh/"), "_Rules.yaml");
        assert_eq!(found_with_separator, found);
    }

    #[test]
    fn in_memory_filesystem_shim() {
        add_in_memory_file("virtual/rules/Languages/en/test_Rules.yaml", "key: value");
        let file_path = Path::new("virtual/rules/Languages/en/test_Rules.yaml");
        let dir_path = Path::new("virtual/rules/Languages/en");

        assert!(is_file_shim(file_path));
        assert!(is_dir_shim(dir_path));
        assert_eq!(read_to_string_shim(file_path).unwrap(), "key: value");

        let found = find_files_in_dir_that_ends_with_shim(dir_path, "_Rules.yaml");
        assert_eq!(found, vec!["test_Rules.yaml".to_string()]);
    }
}
