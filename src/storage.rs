//! Size-limited import and atomic persistence. Never overwrite an unreadable recovery source.
use crate::model::*;
use crate::workspace::{SavedHistory, Workspace};
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub struct Store {
    pub path: PathBuf,
}
pub struct Loaded {
    pub document: Document,
    pub(crate) history: SavedHistory,
    pub warning: Option<String>,
    pub recovered: bool,
}
impl Store {
    pub fn default_path() -> PathBuf {
        if let Some(path) = std::env::var_os("MINDNOTES_DATA_DIR") {
            return PathBuf::from(path).join("board.json");
        }
        if let Some(path) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(path).join("MindNotes-RS/board.json");
        }
        if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(path).join("mindnotes-rs/board.json");
        }
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".local/share/mindnotes-rs/board.json")
    }
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
    pub fn acquire_lock(&self) -> Result<File, String> {
        let parent = self.path.parent().ok_or("保存路径无效")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path.with_extension("lock"))
            .map_err(|e| e.to_string())?;
        file.try_lock()
            .map_err(|e| format!("无法独占本地画板（可能已有窗口打开）：{e}"))?;
        Ok(file)
    }
    pub fn backup_path(&self) -> PathBuf {
        self.path.with_extension("json.bak")
    }
    pub fn load(&self) -> Result<Loaded, String> {
        match read_local(&self.path) {
            Ok(loaded) => Ok(loaded),
            Err(error) => {
                let missing = !self.path.try_exists().map_err(|e| e.to_string())?;
                let backup_exists = self.backup_path().try_exists().map_err(|e| e.to_string())?;
                if missing && !backup_exists {
                    return Ok(Loaded {
                        document: Document::default(),
                        history: SavedHistory::default(),
                        warning: None,
                        recovered: false,
                    });
                }
                let mut loaded = read_local(&self.backup_path()).map_err(|backup_error|
                    format!("自动保存文件无法读取：{error}；备份也无法读取：{backup_error}。本次已停用自动保存，请用“导出 JSON”另存。"))?;
                if !missing {
                    let preserved = self
                        .path
                        .with_extension(format!("corrupt-{}.json", new_id()));
                    fs::copy(&self.path, &preserved)
                        .map_err(|e| format!("无法保留损坏文件，已停用自动保存：{e}"))?;
                }
                loaded.warning = Some(format!(
                    "已从上一份有效备份恢复；损坏原件已保留。{}",
                    loaded.warning.unwrap_or_default()
                ));
                loaded.recovered = true;
                Ok(loaded)
            }
        }
    }
    pub fn save(&self, document: &Document) -> Result<(), String> {
        let bytes = encode(document)?;
        self.save_bytes(&bytes)
    }
    pub fn save_workspace(&self, workspace: &Workspace) -> Result<(), String> {
        let document_bytes = encode(&workspace.document)?;
        let budget = (MAX_JSON_BYTES as usize)
            .saturating_sub(document_bytes.len() + 256)
            .min(16 * 1024 * 1024);
        let history = workspace.history_for_save(budget)?;
        let mut root: Value = serde_json::from_slice(&document_bytes).map_err(|e| e.to_string())?;
        root["nativeHistory"] = serde_json::to_value(history).map_err(|e| e.to_string())?;
        let bytes = serde_json::to_vec(&root).map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_JSON_BYTES {
            return Err("会话保存超过 25 MB 上限".into());
        }
        self.save_bytes(&bytes)
    }
    fn save_bytes(&self, bytes: &[u8]) -> Result<(), String> {
        // Only a valid previous board is eligible to replace the good backup.
        if let Ok(previous) = read_limited(&self.path)
            && parse(&previous).is_ok()
        {
            atomic_write(&self.backup_path(), &previous)?;
        }
        atomic_write(&self.path, bytes)
    }
}
fn read_local(path: &Path) -> Result<Loaded, String> {
    let bytes = read_limited(path)?;
    let document = parse(&bytes)?;
    let root: Value =
        serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(&bytes))
            .map_err(|e| e.to_string())?;
    let history = root
        .get("nativeHistory")
        .map(|value| -> Result<SavedHistory, String> {
            let count = ["undo", "redo"]
                .into_iter()
                .map(|key| value[key].as_array().map_or(0, Vec::len))
                .sum::<usize>();
            if count > 64 {
                return Err("历史条数超过上限".into());
            }
            let mut history: SavedHistory =
                serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
            if history.version != 1 {
                return Err("历史版本不受支持".into());
            }
            let mut total = 0;
            for document in history.undo.iter_mut().chain(&mut history.redo) {
                document.extra.remove("undoStack");
                document.extra.remove("redoStack");
                document.normalize_and_validate()?;
                total += document.estimated_bytes();
                if total > 64 * 1024 * 1024 {
                    return Err("历史内存超过上限".into());
                }
            }
            Ok(history)
        })
        .transpose();
    let (history, warning) = match history {
        Ok(history) => (history.unwrap_or_default(), None),
        Err(error) => (
            SavedHistory::default(),
            Some(format!("画板已读取，撤销历史无效已忽略：{error}")),
        ),
    };
    Ok(Loaded {
        document,
        history,
        warning,
        recovered: false,
    })
}
pub fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| format!("{}：{e}", path.display()))?;
    let mut bytes = Vec::new();
    file.take(MAX_JSON_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_JSON_BYTES {
        return Err("JSON 文件超过 25 MB 上限".into());
    }
    Ok(bytes)
}
pub fn read_document(path: &Path) -> Result<Document, String> {
    parse(&read_limited(path)?)
}
pub fn parse(bytes: &[u8]) -> Result<Document, String> {
    if bytes.len() as u64 > MAX_JSON_BYTES {
        return Err("JSON 文件超过 25 MB 上限".into());
    }
    let root: Value =
        serde_json::from_slice(bytes.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(bytes))
            .map_err(|e| format!("JSON 格式错误：{e}"))?;
    let payload = if root.get("format").and_then(Value::as_str) == Some("mindnotes-pro-backup") {
        if !matches!(root.get("version").and_then(Value::as_u64), Some(4 | 5)) {
            return Err("只支持 v4/v5 备份".into());
        }
        root.get("document").cloned().ok_or("备份缺少 document")?
    } else if matches!(
        root.get("schemaVersion").and_then(Value::as_u64),
        Some(4 | 5)
    ) || root.get("version").and_then(Value::as_u64) == Some(3)
    {
        root
    } else {
        return Err("无法识别文件；请选择 MindNotes Pro v4/v5 JSON 备份".into());
    };
    let mut document: Document =
        serde_json::from_value(payload).map_err(|e| format!("文档字段无效：{e}"))?;
    // Web history is runtime-specific, potentially very large, and cannot be replayed by this editor.
    document.extra.remove("undoStack");
    document.extra.remove("redoStack");
    document.normalize_and_validate()?;
    Ok(document)
}
pub fn encode(document: &Document) -> Result<Vec<u8>, String> {
    let mut validated = document.clone();
    validated.normalize_and_validate()?;
    let bytes = serde_json::to_vec_pretty(&json!({
        "format":"mindnotes-pro-backup", "version":5, "exportedAt":iso_timestamp(), "document":validated
    })).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_JSON_BYTES {
        return Err("文档超过 25 MB，无法保存；请减少图片或元素数量".into());
    }
    Ok(bytes)
}
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| format!("无法创建保存目录：{e}"))?;
    let temp = parent.join(format!(".mindnotes-{}.tmp", new_id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        // std::fs::rename uses replace-existing semantics on Windows too. Never delete the destination first.
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map_err(|e| format!("保存 {} 失败：{e}", path.display()))
}
fn iso_timestamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    // Gregorian civil date from days since the Unix epoch.
    let z = seconds as i64 / 86400 + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let y = y + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600 % 24,
        seconds / 60 % 60,
        seconds % 60
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workspace_history_roundtrips_both_sides_and_backup_recovers_them() {
        let dir = TestDir::new();
        let store = Store::new(dir.0.join("board.json"));
        let mut workspace = Workspace::new(Document::default());
        workspace.edit(|d| d.title = "one".into());
        workspace.edit(|d| d.title = "two".into());
        workspace.undo();
        store.save_workspace(&workspace).unwrap();
        let loaded = store.load().unwrap();
        let mut restored = Workspace::new(loaded.document);
        restored.restore_history(loaded.history);
        assert!(!restored.dirty());
        assert!(restored.can_undo() && restored.can_redo());
        restored.redo();
        assert_eq!(restored.document.title, "two");
        restored.undo();
        assert_eq!(restored.document.title, "one");
        restored.undo();
        assert_eq!(restored.document, Document::default());
        restored.redo();
        assert_eq!(restored.document.title, "one");
        store.save_workspace(&restored).unwrap();
        fs::write(&store.path, b"truncated").unwrap();
        let loaded = store.load().unwrap();
        assert!(loaded.recovered);
        let mut restored = Workspace::new(loaded.document);
        restored.restore_history(loaded.history);
        assert_eq!(restored.document.title, "one");
        restored.redo();
        assert_eq!(restored.document.title, "two");
        restored.undo();
        restored.edit(|d| d.title = "new branch".into());
        assert!(!restored.can_redo());
        assert!(
            !String::from_utf8(encode(&restored.document).unwrap())
                .unwrap()
                .contains("nativeHistory")
        );
    }
    #[test]
    fn bad_native_history_does_not_discard_valid_ink() {
        let dir = TestDir::new();
        let store = Store::new(dir.0.join("board.json"));
        let mut workspace = Workspace::new(Document::default());
        workspace.edit(|d| d.title = "retained board".into());
        store.save_workspace(&workspace).unwrap();
        let mut root: Value = serde_json::from_slice(&fs::read(&store.path).unwrap()).unwrap();
        root["nativeHistory"]["undo"][0]["elements"] =
            json!([{"type":"shape","kind":"rectangle","id":"bad","w":-1}]);
        fs::write(&store.path, serde_json::to_vec(&root).unwrap()).unwrap();
        let loaded = store.load().unwrap();
        assert_eq!(loaded.document.title, "retained board");
        assert!(loaded.warning.unwrap().contains("撤销历史"));
        assert!(loaded.history.undo.is_empty());
        assert_eq!(
            parse(&fs::read(&store.path).unwrap()).unwrap().title,
            "retained board"
        );
    }
    #[test]
    fn saved_history_budget_keeps_adjacent_states_without_skips() {
        let mut workspace = Workspace::new(Document::default());
        for i in 0..8 {
            workspace.edit(|d| d.title = format!("state {i}"));
        }
        workspace.undo();
        workspace.undo();
        let all = workspace.history_for_save(1_000_000).unwrap();
        let budget = 128
            + serde_json::to_vec(all.undo.last().unwrap()).unwrap().len()
            + 1
            + serde_json::to_vec(all.redo.last().unwrap()).unwrap().len()
            + 1;
        let limited = workspace.history_for_save(budget).unwrap();
        assert_eq!(limited.undo.len(), 1);
        assert_eq!(limited.redo.len(), 1);
        assert_eq!(limited.undo[0].title, "state 4");
        assert_eq!(limited.redo[0].title, "state 6");
        assert!(workspace.history_for_save(100).unwrap().undo.is_empty());
    }
    struct TestDir(PathBuf);
    impl TestDir {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("mindnotes-test-{}", new_id())))
        }
    }
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn imports_web_backup_normalizes_layers_and_preserves_optional_metadata() {
        let data = br##"{"format":"mindnotes-pro-backup","version":4,"document":{"title":"Old","bgColor":"#fff","elements":[{"type":"text","id":"a","x":1,"y":2,"width":100,"height":40,"content":"hello","fontSize":20,"color":"#123456","fontWeight":"bold","originalContent":"hello","rotation":0.2}]}}"##;
        let d = parse(data).unwrap();
        assert_eq!(d.layers.len(), 1);
        let Element::Text(t) = &d.elements[0] else {
            panic!()
        };
        assert_eq!(t.extra["fontWeight"], "bold");
        let again = parse(&encode(&d).unwrap()).unwrap();
        assert_eq!(d, again);
    }
    #[test]
    fn rejects_duplicate_ids_and_future_versions_without_mutating_any_board() {
        let mut value = serde_json::to_value(Document::default()).unwrap();
        value["schemaVersion"] = json!(5);
        let element = json!({"type":"stroke","id":"dup","points":[[0,0]],"size":2,"color":"#000"});
        value["elements"] = json!([element, element]);
        assert!(
            parse(&serde_json::to_vec(&value).unwrap())
                .unwrap_err()
                .contains("重复")
        );
        value = json!({"format":"mindnotes-pro-backup","version":99,"document":{}});
        assert!(parse(&serde_json::to_vec(&value).unwrap()).is_err());
    }
    #[test]
    fn saves_atomically_keeps_previous_good_version_and_recovers_corruption() {
        let dir = TestDir::new();
        let store = Store::new(dir.0.join("board.json"));
        let a = Document::default();
        store.save(&a).unwrap();
        let mut b = a.clone();
        b.title = "second".into();
        store.save(&b).unwrap();
        assert_eq!(store.load().unwrap().document, b);
        assert_eq!(read_document(&store.backup_path()).unwrap(), a);
        fs::write(&store.path, b"truncated {").unwrap();
        let recovered = store.load().unwrap();
        assert!(recovered.recovered);
        assert_eq!(recovered.document, a);
        assert!(
            fs::read_dir(&dir.0).unwrap().any(|e| e
                .unwrap()
                .path()
                .to_string_lossy()
                .contains("corrupt-"))
        );
        store.save(&recovered.document).unwrap();
        assert_eq!(store.load().unwrap().document, a);
    }
    #[test]
    fn unrecoverable_file_is_not_replaced_on_load() {
        let dir = TestDir::new();
        fs::create_dir_all(&dir.0).unwrap();
        let store = Store::new(dir.0.join("board.json"));
        fs::write(&store.path, b"broken").unwrap();
        assert!(store.load().is_err());
        assert_eq!(fs::read(&store.path).unwrap(), b"broken");
    }

    #[test]
    fn concurrent_windows_cannot_both_acquire_the_board_lock() {
        let dir = TestDir::new();
        let store = Store::new(dir.0.join("board.json"));
        let first = store.acquire_lock().unwrap();
        assert!(store.acquire_lock().is_err());
        drop(first);
        assert!(store.acquire_lock().is_ok());
    }
}
