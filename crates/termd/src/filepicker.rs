use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub modified: Option<SystemTime>,
}

#[derive(Debug)]
pub struct FilePicker {
    pub cwd: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected: usize,
    pub filter: String,
    pub filtering: bool,
}

impl FilePicker {
    pub fn new(cwd: PathBuf) -> Self {
        let mut picker = Self {
            cwd,
            entries: Vec::new(),
            selected: 0,
            filter: String::new(),
            filtering: false,
        };
        picker.scan_directory();
        picker
    }

    pub fn scan_directory(&mut self) {
        self.entries.clear();
        self.selected = 0;

        let read_dir = match fs::read_dir(&self.cwd) {
            Ok(rd) => rd,
            Err(_) => return,
        };

        let mut dirs: Vec<FileEntry> = Vec::new();
        let mut files: Vec<FileEntry> = Vec::new();

        for entry in read_dir.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            // Skip hidden files/dirs
            if name.starts_with('.') {
                continue;
            }

            let metadata = entry.metadata().ok();
            let is_dir = metadata.as_ref().is_some_and(|m| m.is_dir());
            let modified = metadata.and_then(|m| m.modified().ok());

            if is_dir {
                dirs.push(FileEntry {
                    name,
                    path,
                    is_dir: true,
                    modified,
                });
            } else if name.ends_with(".md") {
                files.push(FileEntry {
                    name,
                    path,
                    is_dir: false,
                    modified,
                });
            }
        }

        // Sort dirs alphabetically
        dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

        // Sort files by modified time (newest first)
        files.sort_by(|a, b| {
            let time_a = a.modified.unwrap_or(SystemTime::UNIX_EPOCH);
            let time_b = b.modified.unwrap_or(SystemTime::UNIX_EPOCH);
            time_b.cmp(&time_a)
        });

        self.entries.extend(dirs);
        self.entries.extend(files);
    }

    pub fn filtered_entries(&self) -> Vec<(usize, &FileEntry)> {
        if self.filter.is_empty() {
            self.entries.iter().enumerate().collect()
        } else {
            let lower_filter = self.filter.to_lowercase();
            self.entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.name.to_lowercase().contains(&lower_filter))
                .collect()
        }
    }

    pub fn move_up(&mut self) {
        let count = self.filtered_entries().len();
        if count == 0 {
            return;
        }
        if self.selected > 0 {
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        let count = self.filtered_entries().len();
        if count == 0 {
            return;
        }
        if self.selected + 1 < count {
            self.selected += 1;
        }
    }

    /// Returns the selected entry from the filtered list.
    pub fn selected_entry(&self) -> Option<&FileEntry> {
        let filtered = self.filtered_entries();
        filtered.get(self.selected).map(|(_, e)| *e)
    }

    /// Open selected entry. Returns Some(path) if a .md file was selected.
    pub fn open_selected(&mut self) -> Option<PathBuf> {
        let entry = self.selected_entry()?.clone();
        if entry.is_dir {
            self.enter_directory(entry.path);
            None
        } else {
            Some(entry.path)
        }
    }

    pub fn enter_directory(&mut self, path: PathBuf) {
        self.cwd = path;
        self.filter.clear();
        self.filtering = false;
        self.scan_directory();
    }

    pub fn go_parent(&mut self) {
        if let Some(parent) = self.cwd.parent() {
            let parent = parent.to_path_buf();
            self.cwd = parent;
            self.filter.clear();
            self.filtering = false;
            self.scan_directory();
        }
    }

    pub fn start_filter(&mut self) {
        self.filtering = true;
    }

    pub fn add_filter_char(&mut self, ch: char) {
        self.filter.push(ch);
        self.selected = 0;
    }

    pub fn delete_filter_char(&mut self) {
        if self.filter.pop().is_none() {
            // Filter was already empty -> go to parent directory
            self.filtering = false;
            self.go_parent();
        }
        self.selected = 0;
    }

    pub fn cancel_filter(&mut self) {
        self.filter.clear();
        self.filtering = false;
        self.selected = 0;
    }

    pub fn file_count(&self) -> usize {
        self.entries.iter().filter(|e| !e.is_dir).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_scan_directory() {
        let dir = std::env::temp_dir().join("termd_test_picker");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.md"), "# A").unwrap();
        fs::write(dir.join("b.md"), "# B").unwrap();
        fs::write(dir.join("c.txt"), "not md").unwrap();
        fs::create_dir_all(dir.join("subdir")).unwrap();

        let picker = FilePicker::new(dir.clone());

        // Should have subdir + 2 .md files
        assert_eq!(picker.entries.len(), 3);
        assert!(picker.entries[0].is_dir);
        assert!(!picker.entries[1].is_dir);
        assert!(!picker.entries[2].is_dir);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_filter() {
        let dir = std::env::temp_dir().join("termd_test_filter");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("readme.md"), "").unwrap();
        fs::write(dir.join("notes.md"), "").unwrap();

        let mut picker = FilePicker::new(dir.clone());
        picker.add_filter_char('r');
        let filtered = picker.filtered_entries();
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].1.name, "readme.md");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_navigation() {
        let dir = std::env::temp_dir().join("termd_test_nav");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.md"), "").unwrap();
        fs::write(dir.join("b.md"), "").unwrap();

        let mut picker = FilePicker::new(dir.clone());
        assert_eq!(picker.selected, 0);
        picker.move_down();
        assert_eq!(picker.selected, 1);
        picker.move_up();
        assert_eq!(picker.selected, 0);
        // Can't go above 0
        picker.move_up();
        assert_eq!(picker.selected, 0);

        let _ = fs::remove_dir_all(&dir);
    }
}
