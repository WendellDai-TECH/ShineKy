// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: i64,
    pub name: String,
    pub target: String,
    pub category: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_image: Option<String>,
    #[serde(default)]
    pub run_as_admin: bool,
    pub created_at: i64,
    pub last_launched: Option<i64>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct BackupPayload {
    pub version: u32,
    pub exported_at: i64,
    pub items: Vec<Item>,
    pub settings: std::collections::HashMap<String, String>,
}
#[derive(Debug, Serialize)]
pub struct BackupRestoreSummary {
    pub restored_items: usize,
    pub skipped_items: usize,
    pub restored_settings: usize,
    pub safety_backup_path: String,
}
pub struct Store {
    conn: Mutex<Connection>,
}
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}
fn infer(target: &str) -> String {
    if target.starts_with("http://") || target.starts_with("https://") {
        "网址".into()
    } else if std::path::Path::new(target).is_dir() {
        "文件夹".into()
    } else {
        "文件".into()
    }
}
fn normalize_custom_icon(raw: Option<&str>) -> Result<Option<String>, String> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    // Tool manifests may reference a Lucide icon by name; the UI draws it
    // with the current colour, so no image data is stored.
    if trimmed.starts_with("lucide:") {
        let name = &trimmed["lucide:".len()..];
        if name.is_empty()
            || name.len() > 64
            || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err("自定义图标格式无效，Lucide 图标名只能包含字母、数字和连字符".into());
        }
        return Ok(Some(trimmed.to_string()));
    }
    if !trimmed.starts_with("data:image/") {
        return Err("自定义图标格式无效，仅支持图片数据".into());
    }
    if trimmed.len() > 512_000 {
        return Err("自定义图标体积过大，请选择更小的图片（不超过 500KB）".into());
    }
    Ok(Some(trimmed.to_string()))
}
fn normalize_cover_image(raw: Option<&str>) -> Result<Option<String>, String> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.starts_with("data:image/") {
        return Err("封面图片格式无效，仅支持图片数据".into());
    }
    if trimmed.len() > 2_500_000 {
        return Err("封面图片体积过大，请选择更小的图片（不超过 2MB）".into());
    }
    Ok(Some(trimmed.to_string()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migrates_legacy_item_table_without_data_loss() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("legacy.db");
        {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch("CREATE TABLE item(id INTEGER PRIMARY KEY AUTOINCREMENT,name TEXT NOT NULL,target TEXT NOT NULL,kind TEXT NOT NULL,created_at INTEGER NOT NULL); INSERT INTO item(name,target,kind,created_at) VALUES('旧项目','C:/legacy.exe','文件',1);").unwrap();
        }
        let s = Store::at(path).unwrap();
        let old = s.list().unwrap();
        assert_eq!(old.len(), 1);
        assert_eq!(old[0].name, "旧项目");
        assert_eq!(old[0].category, "常用收藏");
        assert_eq!(old[0].last_launched, None);
    }
    #[test]
    fn roundtrip_and_reopen() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("test.db");
        let s = Store::at(path.clone()).unwrap();
        let item = s
            .add("测试", "https://example.org", "网址", "常用收藏")
            .unwrap();
        assert!(s.add("重复", &item.target, "网址", "开发工具").is_err());
        s.setting("theme", "dark").unwrap();
        drop(s);
        let s = Store::at(path).unwrap();
        assert_eq!(s.list().unwrap()[0].name, "测试");
        assert_eq!(s.list().unwrap()[0].category, "常用收藏");
        assert_eq!(s.settings().unwrap()["theme"], "dark");
        s.remove(item.id).unwrap();
        assert!(s.list().unwrap().is_empty());
    }

    #[test]
    fn removing_local_entries_preserves_original_file_and_folder() {
        let tmp = tempfile::tempdir().unwrap();
        let database = tmp.path().join("removal.db");
        let file = tmp.path().join("keep.txt");
        let folder = tmp.path().join("keep-folder");
        std::fs::write(&file, b"original file contents").unwrap();
        std::fs::create_dir(&folder).unwrap();

        let store = Store::at(database).unwrap();
        let file_entry = store
            .add("文件验收", file.to_str().unwrap(), "文件", "常用收藏")
            .unwrap();
        let folder_entry = store
            .add("目录验收", folder.to_str().unwrap(), "文件夹", "常用收藏")
            .unwrap();

        store.remove(file_entry.id).unwrap();
        store.remove(folder_entry.id).unwrap();

        assert!(store.by_id(file_entry.id).unwrap().is_none());
        assert!(store.by_id(folder_entry.id).unwrap().is_none());
        assert_eq!(std::fs::read(&file).unwrap(), b"original file contents");
        assert!(folder.is_dir());
        assert!(store.list().unwrap().is_empty());
    }

    #[test]
    fn updates_item_name_category_and_target_without_losing_id() {
        let tmp = tempfile::tempdir().unwrap();
        let database = tmp.path().join("update.db");
        let store = Store::at(database).unwrap();
        let item = store
            .add("原名称", "https://example.org", "网址", "常用收藏")
            .unwrap();
        let updated = store
            .update(item.id, "新名称", "https://example.com", "网址", "开发工具")
            .unwrap();
        assert_eq!(updated.id, item.id);
        assert_eq!(updated.name, "新名称");
        assert_eq!(updated.target, "https://example.com");
        assert_eq!(updated.category, "开发工具");
    }

    #[test]
    fn renames_categories_and_exports_restores_backup_safely() {
        let tmp = tempfile::tempdir().unwrap();
        let src_db = tmp.path().join("src.db");
        let dst_db = tmp.path().join("dst.db");

        let src = Store::at(src_db).unwrap();
        src.add("文档", "https://example.org", "网址", "旧分类")
            .unwrap();
        src.setting("skin", "鸢尾紫").unwrap();
        let moved = src.rename_category("旧分类", "新分类").unwrap();
        assert_eq!(moved, 1);
        assert_eq!(src.list().unwrap()[0].category, "新分类");

        let json = src.export_backup_json().unwrap();
        let dst = Store::at(dst_db).unwrap();
        dst.add("已有项", "https://example.com", "网址", "常用收藏")
            .unwrap();
        let summary = dst
            .import_backup_json(&json, "safety.json".to_string())
            .unwrap();
        assert_eq!(summary.restored_items, 1);
        assert_eq!(summary.skipped_items, 0);
        assert_eq!(dst.list().unwrap().len(), 2);
        assert_eq!(dst.settings().unwrap()["skin"], "鸢尾紫");
    }
    #[test]
    fn reorders_items_and_persists_across_reopen() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("order.db");
        let s = Store::at(p.clone()).unwrap();
        let a = s
            .add("A", "https://a.example.com", "网址", "常用收藏")
            .unwrap();
        let b = s
            .add("B", "https://b.example.com", "网址", "常用收藏")
            .unwrap();
        let c = s
            .add("C", "https://c.example.com", "网址", "常用收藏")
            .unwrap();
        s.reorder_items(&[b.id, c.id, a.id]).unwrap();
        drop(s);
        let reopened = Store::at(p).unwrap();
        let names: Vec<String> = reopened
            .list()
            .unwrap()
            .into_iter()
            .map(|x| x.name)
            .collect();
        assert_eq!(names, vec!["B", "C", "A"]);
    }
    #[test]
    fn persists_custom_icon_across_update_and_backup_restore() {
        let d = tempfile::tempdir().unwrap();
        let src_path = d.path().join("src_icon.db");
        let dst_path = d.path().join("dst_icon.db");
        let src = Store::at(src_path).unwrap();
        let icon_uri = "data:image/svg+xml;base64,PHN2Zz48L3N2Zz4=";
        let created = src
            .add_with_resolved_target_and_icon(
                "示例网站",
                "https://example.com",
                "https://example.com",
                "网址",
                "常用收藏",
                Some(icon_uri),
            )
            .unwrap();
        assert_eq!(created.custom_icon.as_deref(), Some(icon_uri));
        let backup = src.export_backup_json().unwrap();

        let dst = Store::at(dst_path).unwrap();
        let summary = dst
            .import_backup_json(&backup, "safety.json".into())
            .unwrap();
        assert_eq!(summary.restored_items, 1);
        let restored = &dst.list().unwrap()[0];
        assert_eq!(restored.custom_icon.as_deref(), Some(icon_uri));

        let cleared = dst
            .update_with_resolved_target_and_icon(
                restored.id,
                "示例网站",
                "https://example.com",
                "https://example.com",
                "网址",
                "常用收藏",
                Some(""),
            )
            .unwrap();
        assert!(cleared.custom_icon.is_none());
    }
}
impl Store {
    pub fn data_dir() -> Result<PathBuf, String> {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
            .ok_or("找不到 Windows 本地应用数据目录")?
            .join("ShineKy");
        std::fs::create_dir_all(&base).map_err(|e| format!("无法创建数据目录：{e}"))?;
        Ok(base)
    }
    pub fn open() -> Result<Self, String> {
        Self::at(Self::data_dir()?.join("shineky.db"))
    }
    pub fn at(path: PathBuf) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| format!("打开本地数据库失败：{e}"))?;
        conn.pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| e.to_string())?;
        conn.execute_batch("CREATE TABLE IF NOT EXISTS item(id INTEGER PRIMARY KEY AUTOINCREMENT,name TEXT NOT NULL CHECK(length(name)>0 AND length(name)<=180),target TEXT NOT NULL CHECK(length(target)>0 AND length(target)<=4096),kind TEXT NOT NULL,category TEXT NOT NULL DEFAULT '常用收藏',created_at INTEGER NOT NULL,last_launched INTEGER);CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);").map_err(|e|format!("初始化数据库失败：{e}"))?;
        let has_column = |column: &str| -> Result<bool, String> {
            let mut stmt = conn
                .prepare("PRAGMA table_info(item)")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| r.get::<_, String>(1))
                .map_err(|e| e.to_string())?;
            let names = rows
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            Ok(names.iter().any(|name| name == column))
        };
        if !has_column("category")? {
            conn.execute(
                "ALTER TABLE item ADD COLUMN category TEXT NOT NULL DEFAULT '常用收藏'",
                [],
            )
            .map_err(|e| format!("升级本地数据失败：{e}"))?;
        }
        if !has_column("last_launched")? {
            conn.execute("ALTER TABLE item ADD COLUMN last_launched INTEGER", [])
                .map_err(|e| format!("升级本地数据失败：{e}"))?;
        }
        if !has_column("sort_order")? {
            conn.execute(
                "ALTER TABLE item ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(|e| format!("升级本地数据失败：{e}"))?;
        }
        if !has_column("custom_icon")? {
            conn.execute("ALTER TABLE item ADD COLUMN custom_icon TEXT", [])
                .map_err(|e| format!("升级本地数据失败：{e}"))?;
        }
        if !has_column("cover_image")? {
            conn.execute("ALTER TABLE item ADD COLUMN cover_image TEXT", [])
                .map_err(|e| format!("升级本地数据失败：{e}"))?;
        }
        if !has_column("run_as_admin")? {
            conn.execute(
                "ALTER TABLE item ADD COLUMN run_as_admin INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(|e| format!("升级本地数据失败：{e}"))?;
        }
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS pocket_entry(
                pocket_id INTEGER NOT NULL,
                item_id INTEGER NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0,
                added_at INTEGER NOT NULL,
                PRIMARY KEY(pocket_id, item_id)
            );
            CREATE INDEX IF NOT EXISTS pocket_entry_item ON pocket_entry(item_id);
            CREATE TABLE IF NOT EXISTS extension(
                id TEXT PRIMARY KEY,
                version TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'store',
                fingerprint TEXT,
                state TEXT NOT NULL DEFAULT 'ok',
                installed_at INTEGER NOT NULL,
                manifest_json TEXT
            );",
        )
        .map_err(|e| format!("初始化扩展表失败：{e}"))?;
        // A pocket may sit on several category boards: its alias tiles share
        // the owner's `pocket://<id>` target. Keep targets unique for every
        // other kind (same file twice is still rejected) but exempt pockets.
        conn.execute_batch(
            "DROP INDEX IF EXISTS item_target_unique;
             CREATE UNIQUE INDEX IF NOT EXISTS item_target_unique
                 ON item(target COLLATE NOCASE) WHERE kind <> '收纳格';",
        )
        .map_err(|e| format!("更新条目唯一索引失败：{e}"))?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.conn
            .lock()
            .map_err(|_| "本地数据库正忙，请稍后重试".into())
    }
    fn decode(r: &rusqlite::Row<'_>) -> rusqlite::Result<Item> {
        Ok(Item {
            id: r.get(0)?,
            name: r.get(1)?,
            target: r.get(2)?,
            category: r.get(3)?,
            kind: r.get(4)?,
            icon: None,
            custom_icon: r.get(7)?,
            cover_image: r.get(8)?,
            run_as_admin: r.get::<_, i64>(9)? != 0,
            created_at: r.get(5)?,
            last_launched: r.get(6)?,
        })
    }
    pub fn list(&self) -> Result<Vec<Item>, String> {
        let c = self.lock()?;
        let mut q=c.prepare("SELECT id,name,target,category,kind,created_at,last_launched,custom_icon,cover_image,run_as_admin FROM item ORDER BY CASE WHEN sort_order > 0 THEN 0 ELSE 1 END ASC, sort_order ASC, created_at DESC, id DESC").map_err(|e|e.to_string())?;
        let result = q
            .query_map([], Self::decode)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string());
        result
    }
    pub fn reorder_items(&self, ids: &[i64]) -> Result<(), String> {
        let mut c = self.lock()?;
        let tx = c
            .transaction()
            .map_err(|e| format!("开始排序事务失败：{e}"))?;
        for (idx, id) in ids.iter().enumerate() {
            tx.execute(
                "UPDATE item SET sort_order=?1 WHERE id=?2",
                params![(idx as i64) + 1, id],
            )
            .map_err(|e| format!("保存项目排序失败：{e}"))?;
        }
        tx.commit().map_err(|e| format!("提交排序事务失败：{e}"))?;
        Ok(())
    }
    /// Move `id` so that it sits where `anchor` currently is, shifting the
    /// anchor and everything after it one slot down. Used when dropping an
    /// icon onto another one turns them into a folder, so the folder appears
    /// where the target icon was instead of at the front of the list.
    pub fn move_item_to_anchor(&self, id: i64, anchor: i64) -> Result<(), String> {
        if id == anchor {
            return Ok(());
        }
        let mut c = self.lock()?;
        let mut order: Vec<i64> = {
            let mut q = c
                .prepare(
                    "SELECT id FROM item ORDER BY CASE WHEN sort_order > 0 THEN 0 ELSE 1 END ASC, sort_order ASC, created_at DESC, id DESC",
                )
                .map_err(|e| e.to_string())?;
            let rows = q
                .query_map([], |r| r.get::<_, i64>(0))
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            rows
        };
        order.retain(|x| *x != id);
        let at = order
            .iter()
            .position(|x| *x == anchor)
            .map(|p| p + 1)
            .unwrap_or(order.len());
        order.insert(at, id);
        let tx = c
            .transaction()
            .map_err(|e| format!("开始排序事务失败：{e}"))?;
        for (idx, item) in order.iter().enumerate() {
            tx.execute(
                "UPDATE item SET sort_order=?1 WHERE id=?2",
                params![(idx as i64) + 1, item],
            )
            .map_err(|e| format!("保存项目排序失败：{e}"))?;
        }
        tx.commit().map_err(|e| format!("提交排序事务失败：{e}"))?;
        Ok(())
    }
    pub fn add(
        &self,
        name: &str,
        target: &str,
        kind: &str,
        category: &str,
    ) -> Result<Item, String> {
        self.add_with_resolved_target(name, target, target, kind, category)
    }
    pub fn add_with_resolved_target(
        &self,
        name: &str,
        target: &str,
        resolved_target: &str,
        kind: &str,
        category: &str,
    ) -> Result<Item, String> {
        self.add_with_resolved_target_and_icon(name, target, resolved_target, kind, category, None)
    }
    pub fn add_with_resolved_target_and_icon(
        &self,
        name: &str,
        target: &str,
        resolved_target: &str,
        kind: &str,
        category: &str,
        custom_icon: Option<&str>,
    ) -> Result<Item, String> {
        self.add_with_cover(
            name,
            target,
            resolved_target,
            kind,
            category,
            custom_icon,
            None,
            false,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn add_with_cover(
        &self,
        name: &str,
        target: &str,
        resolved_target: &str,
        kind: &str,
        category: &str,
        custom_icon: Option<&str>,
        cover_image: Option<&str>,
        run_as_admin: bool,
    ) -> Result<Item, String> {
        let c = self.lock()?;
        if name.trim().is_empty()
            || name.chars().count() > 180
            || target.trim().is_empty()
            || target.len() > 4096
        {
            return Err("项目名称或路径不合法".into());
        }
        if !["文件", "文件夹", "网址"].contains(&kind) {
            return Err("项目类型无效".into());
        }
        let inferred = infer(resolved_target);
        if kind != inferred {
            return Err("项目类型和目标不一致；请重新选择文件、文件夹或网址".into());
        }
        let normalized_icon = normalize_custom_icon(custom_icon)?;
        let normalized_cover = normalize_cover_image(cover_image)?;
        c.execute(
            "INSERT INTO item(name,target,category,kind,created_at,custom_icon,cover_image,run_as_admin) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
            params![name, target, category, kind, now(), normalized_icon, normalized_cover, run_as_admin],
        )
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                "该路径已经添加，请勿重复".into()
            } else {
                format!("添加失败：{e}")
            }
        })?;
        let id = c.last_insert_rowid();
        Self::get(&c, id)?.ok_or_else(|| "项目已保存，但读取失败".into())
    }
    pub fn update(
        &self,
        id: i64,
        name: &str,
        target: &str,
        kind: &str,
        category: &str,
    ) -> Result<Item, String> {
        self.update_with_resolved_target(id, name, target, target, kind, category)
    }
    pub fn update_with_resolved_target(
        &self,
        id: i64,
        name: &str,
        target: &str,
        resolved_target: &str,
        kind: &str,
        category: &str,
    ) -> Result<Item, String> {
        self.update_with_resolved_target_and_icon(
            id,
            name,
            target,
            resolved_target,
            kind,
            category,
            None,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn update_with_resolved_target_and_icon(
        &self,
        id: i64,
        name: &str,
        target: &str,
        resolved_target: &str,
        kind: &str,
        category: &str,
        custom_icon: Option<&str>,
    ) -> Result<Item, String> {
        self.update_with_cover(
            id,
            name,
            target,
            resolved_target,
            kind,
            category,
            custom_icon,
            None,
            false,
            false,
        )
    }

    /// Replace only an item's icon. Used when a package starts declaring an
    /// icon for a tool that was placed earlier with the letter badge.
    pub fn set_custom_icon(&self, id: i64, icon: Option<&str>) -> Result<(), String> {
        let normalized = normalize_custom_icon(icon)?;
        let c = self.lock()?;
        c.execute(
            "UPDATE item SET custom_icon = ?1 WHERE id = ?2",
            params![normalized, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    pub fn update_with_cover(
        &self,
        id: i64,
        name: &str,
        target: &str,
        resolved_target: &str,
        kind: &str,
        category: &str,
        custom_icon: Option<&str>,
        cover_image: Option<&str>,
        clear_cover: bool,
        run_as_admin: bool,
    ) -> Result<Item, String> {
        let c = self.lock()?;
        if name.trim().is_empty()
            || name.chars().count() > 180
            || target.trim().is_empty()
            || target.len() > 4096
        {
            return Err("项目名称或路径不合法".into());
        }
        if !["文件", "文件夹", "网址"].contains(&kind) {
            return Err("项目类型无效".into());
        }
        let inferred = infer(resolved_target);
        if kind != inferred {
            return Err("项目类型和目标不一致；请重新选择文件、文件夹或网址".into());
        }
        let normalized_cover = normalize_cover_image(cover_image)?;
        let changed = if let Some(icon_raw) = custom_icon {
            let normalized_icon = normalize_custom_icon(Some(icon_raw))?;
            if clear_cover {
                c.execute(
                    "UPDATE item SET name=?1, target=?2, kind=?3, category=?4, custom_icon=?5, cover_image=NULL, run_as_admin=?7 WHERE id=?6",
                    params![name, target, kind, category, normalized_icon, id, run_as_admin],
                )
            } else if let Some(cover) = normalized_cover {
                c.execute(
                    "UPDATE item SET name=?1, target=?2, kind=?3, category=?4, custom_icon=?5, cover_image=?6, run_as_admin=?8 WHERE id=?7",
                    params![name, target, kind, category, normalized_icon, cover, id, run_as_admin],
                )
            } else {
                c.execute(
                    "UPDATE item SET name=?1, target=?2, kind=?3, category=?4, custom_icon=?5, run_as_admin=?7 WHERE id=?6",
                    params![name, target, kind, category, normalized_icon, id, run_as_admin],
                )
            }
        } else {
            if clear_cover {
                c.execute(
                    "UPDATE item SET name=?1, target=?2, kind=?3, category=?4, cover_image=NULL, run_as_admin=?6 WHERE id=?5",
                    params![name, target, kind, category, id, run_as_admin],
                )
            } else if let Some(cover) = normalized_cover {
                c.execute(
                    "UPDATE item SET name=?1, target=?2, kind=?3, category=?4, cover_image=?5, run_as_admin=?7 WHERE id=?6",
                    params![name, target, kind, category, cover, id, run_as_admin],
                )
            } else {
                c.execute(
                    "UPDATE item SET name=?1, target=?2, kind=?3, category=?4, run_as_admin=?6 WHERE id=?5",
                    params![name, target, kind, category, id, run_as_admin],
                )
            }
        }
        .map_err(|e| {
            if e.to_string().contains("UNIQUE") {
                "该路径已经添加，请勿重复".into()
            } else {
                format!("更新失败：{e}")
            }
        })?;
        if changed == 0 {
            return Err("项目已不存在，请刷新列表".into());
        }
        Self::get(&c, id)?.ok_or_else(|| "项目已更新，但读取失败".into())
    }
    pub fn by_id(&self, id: i64) -> Result<Option<Item>, String> {
        Self::get(&*self.lock()?, id)
    }
    fn get(c: &Connection, id: i64) -> Result<Option<Item>, String> {
        c.query_row(
            "SELECT id,name,target,category,kind,created_at,last_launched,custom_icon,cover_image,run_as_admin FROM item WHERE id=?1",
            [id],
            Self::decode,
        )
        .optional()
        .map_err(|e| e.to_string())
    }
    pub fn remove(&self, id: i64) -> Result<(), String> {
        let c = self.lock()?;
        c.execute("DELETE FROM pocket_entry WHERE item_id=?1", [id])
            .map_err(|e| e.to_string())?;
        c.execute("DELETE FROM pocket_entry WHERE pocket_id=?1", [id])
            .map_err(|e| e.to_string())?;
        let n = c
            .execute("DELETE FROM item WHERE id=?1", [id])
            .map_err(|e| format!("移除失败：{e}"))?;
        if n == 0 {
            return Err("项目已不存在，请刷新列表".into());
        }
        Ok(())
    }
    pub fn launched(&self, id: i64) -> Result<(), String> {
        self.lock()?
            .execute(
                "UPDATE item SET last_launched=?1 WHERE id=?2",
                params![now(), id],
            )
            .map_err(|e| format!("项目已启动，但无法记录启动时间：{e}"))?;
        Ok(())
    }
    pub fn settings(&self) -> Result<std::collections::HashMap<String, String>, String> {
        let c = self.lock()?;
        let mut q = c
            .prepare("SELECT key,value FROM settings")
            .map_err(|e| e.to_string())?;
        let result = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string());
        result
    }
    pub fn setting(&self, key: &str, value: &str) -> Result<(), String> {
        if key.is_empty() || key.len() > 80 || value.len() > 8192 {
            return Err("设置内容超出允许范围".into());
        }
        self.lock()?.execute("INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![key,value]).map_err(|e|format!("保存设置失败：{e}"))?;
        Ok(())
    }
    pub fn rename_category(&self, old_name: &str, new_name: &str) -> Result<usize, String> {
        let old_trimmed = old_name.trim();
        let new_trimmed = new_name.trim();
        if old_trimmed.is_empty() || new_trimmed.is_empty() || new_trimmed.chars().count() > 40 {
            return Err("分类名称不能为空，且需少于 40 字".into());
        }
        self.lock()?
            .execute(
                "UPDATE item SET category=?1 WHERE category=?2",
                params![new_trimmed, old_trimmed],
            )
            .map_err(|e| format!("更新分类失败：{e}"))
    }
    /// Insert a row bypassing path validation (pockets have a synthetic target).
    pub fn add_item_raw(
        &self,
        name: &str,
        target: &str,
        kind: &str,
        category: &str,
    ) -> Result<Item, String> {
        let n = name.trim();
        if n.is_empty() || n.len() > 180 {
            return Err("名称不能为空，且需少于 180 字".into());
        }
        let c = self.lock()?;
        c.execute(
            "INSERT INTO item(name,target,category,kind,created_at) VALUES(?1,?2,?3,?4,?5)",
            params![n, target, category, kind, now()],
        )
        .map_err(|e| e.to_string())?;
        let id = c.last_insert_rowid();
        drop(c);
        self.by_id(id)?.ok_or_else(|| "创建条目失败".to_string())
    }

    pub fn update_target_only(&self, id: i64, target: &str) -> Result<(), String> {
        let c = self.lock()?;
        c.execute("UPDATE item SET target=?2 WHERE id=?1", params![id, target])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn update_category_only(&self, id: i64, category: &str) -> Result<(), String> {
        let c = self.lock()?;
        c.execute(
            "UPDATE item SET category=?2 WHERE id=?1",
            params![id, category],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Insert a tool item (target is `skext://…`) with an optional data-URL icon.
    pub fn add_with_cover_and_kind(
        &self,
        name: &str,
        target: &str,
        kind: &str,
        category: &str,
        icon: Option<&str>,
        cover: Option<&str>,
    ) -> Result<Item, String> {
        let n = name.trim();
        if n.is_empty() || n.len() > 180 {
            return Err("名称不能为空，且需少于 180 字".into());
        }
        let c = self.lock()?;
        c.execute(
            "INSERT INTO item(name,target,category,kind,created_at,custom_icon,cover_image) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![
                n,
                target,
                category,
                kind,
                now(),
                normalize_custom_icon(icon).ok().flatten(),
                normalize_cover_image(cover).ok().flatten()
            ],
        )
        .map_err(|e| e.to_string())?;
        let id = c.last_insert_rowid();
        drop(c);
        self.by_id(id)?.ok_or_else(|| "创建条目失败".to_string())
    }

    // ---- pockets ----

    pub fn pocket_add(&self, pocket_id: i64, item_id: i64, order: i64) -> Result<(), String> {
        let c = self.lock()?;
        c.execute(
            "INSERT OR REPLACE INTO pocket_entry(pocket_id,item_id,sort_order,added_at) VALUES(?1,?2,?3,?4)",
            params![pocket_id, item_id, order, now()],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn pocket_remove(&self, pocket_id: i64, item_id: i64) -> Result<(), String> {
        let c = self.lock()?;
        c.execute(
            "DELETE FROM pocket_entry WHERE pocket_id=?1 AND item_id=?2",
            params![pocket_id, item_id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn pocket_remove_everywhere(&self, item_id: i64) -> Result<(), String> {
        let c = self.lock()?;
        c.execute("DELETE FROM pocket_entry WHERE item_id=?1", [item_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn pocket_clear(&self, pocket_id: i64) -> Result<(), String> {
        let c = self.lock()?;
        c.execute("DELETE FROM pocket_entry WHERE pocket_id=?1", [pocket_id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn pocket_entries(&self, pocket_id: i64) -> Result<Vec<Item>, String> {
        let c = self.lock()?;
        let mut q = c
            .prepare("SELECT i.id,i.name,i.target,i.category,i.kind,i.created_at,i.last_launched,i.custom_icon,i.cover_image,i.run_as_admin FROM pocket_entry e JOIN item i ON i.id=e.item_id WHERE e.pocket_id=?1 ORDER BY e.sort_order ASC, e.added_at ASC")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([pocket_id], Self::decode)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(rows)
    }

    pub fn pocket_owner(&self, item_id: i64) -> Result<Option<i64>, String> {
        let c = self.lock()?;
        let v = {
            let mut q = c
                .prepare("SELECT pocket_id FROM pocket_entry WHERE item_id=?1")
                .map_err(|e| e.to_string())?;
            q.query_row([item_id], |r| r.get::<_, i64>(0))
                .optional()
                .map_err(|e| e.to_string())?
        };
        Ok(v)
    }

    pub fn pocket_len(&self, pocket_id: i64) -> Result<usize, String> {
        let c = self.lock()?;
        let n = {
            let mut q = c
                .prepare("SELECT COUNT(*) FROM pocket_entry WHERE pocket_id=?1")
                .map_err(|e| e.to_string())?;
            q.query_row([pocket_id], |r| r.get::<_, i64>(0))
                .map_err(|e| e.to_string())?
        };
        Ok(n as usize)
    }

    pub fn pocket_all_members(&self) -> Result<Vec<i64>, String> {
        let c = self.lock()?;
        let mut q = c
            .prepare("SELECT item_id FROM pocket_entry")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(rows)
    }

    pub fn pocket_reorder(&self, pocket_id: i64, item_ids: &[i64]) -> Result<(), String> {
        let c = self.lock()?;
        for (i, id) in item_ids.iter().enumerate() {
            c.execute(
                "UPDATE pocket_entry SET sort_order=?3 WHERE pocket_id=?1 AND item_id=?2",
                params![pocket_id, id, i as i64],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Re-number sort_order 0..n after a removal so later inserts at `len` are ordered.
    pub fn pocket_renormalize(&self, pocket_id: i64) -> Result<(), String> {
        let c = self.lock()?;
        let mut q = c
            .prepare(
                "SELECT item_id FROM pocket_entry WHERE pocket_id=?1 ORDER BY sort_order, added_at",
            )
            .map_err(|e| e.to_string())?;
        let ids: Vec<i64> = q
            .query_map([pocket_id], |r| r.get::<_, i64>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        for (i, id) in ids.iter().enumerate() {
            c.execute(
                "UPDATE pocket_entry SET sort_order=?3 WHERE pocket_id=?1 AND item_id=?2",
                params![pocket_id, id, i as i64],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    /// Items only, serialised as JSON (the container stores items and settings separately).
    pub fn export_items_json(&self) -> Result<Vec<Item>, String> {
        self.list()
    }

    pub fn list_extensions(&self) -> Result<Vec<serde_json::Value>, String> {
        let c = self.lock()?;
        let mut q = c
            .prepare("SELECT id,version,source,fingerprint,state,installed_at,manifest_json FROM extension ORDER BY installed_at")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |r| {
                Ok(serde_json::json!({
                    "id": r.get::<_, String>(0)?,
                    "version": r.get::<_, String>(1)?,
                    "source": r.get::<_, String>(2)?,
                    "fingerprint": r.get::<_, Option<String>>(3)?,
                    "state": r.get::<_, String>(4)?,
                    "installed_at": r.get::<_, i64>(5)?,
                    "manifest": r.get::<_, Option<String>>(6)?.and_then(|m| serde_json::from_str::<serde_json::Value>(&m).ok()),
                }))
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(rows)
    }

    pub fn extension_record_exists(&self, id: &str) -> bool {
        self.lock()
            .and_then(|c| {
                let mut q = c
                    .prepare("SELECT 1 FROM extension WHERE id=?1 AND state='ok'")
                    .map_err(|e| e.to_string())?;
                q.query_row([id], |_| Ok(()))
                    .optional()
                    .map_err(|e| e.to_string())
            })
            .map(|o| o.is_some())
            .unwrap_or(false)
    }

    /// Insert or update an extension record from a JSON object with id/version.
    pub fn upsert_extension_record(&self, entry: &serde_json::Value) -> Result<(), String> {
        let id = entry["id"].as_str().ok_or("扩展记录缺少 id")?;
        let version = entry["version"].as_str().unwrap_or("0.0.0");
        let source = entry["source"].as_str().unwrap_or("store");
        let fingerprint = entry["fingerprint"].as_str();
        let state = entry["state"].as_str().unwrap_or("ok");
        let installed_at = entry["installed_at"].as_i64().unwrap_or_else(now);
        let manifest_json = entry
            .get("manifest")
            .filter(|m| m.is_object())
            .map(|m| m.to_string());
        let c = self.lock()?;
        c.execute(
            "INSERT INTO extension(id,version,source,fingerprint,state,installed_at,manifest_json) VALUES(?1,?2,?3,?4,?5,?6,?7)
             ON CONFLICT(id) DO UPDATE SET version=excluded.version, source=excluded.source, fingerprint=excluded.fingerprint,
             state=excluded.state, manifest_json=COALESCE(excluded.manifest_json, extension.manifest_json)",
            params![id, version, source, fingerprint, state, installed_at, manifest_json],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn extension_fingerprint(&self, id: &str) -> Result<Option<String>, String> {
        let c = self.lock()?;
        let v = {
            let mut q = c
                .prepare("SELECT fingerprint FROM extension WHERE id=?1")
                .map_err(|e| e.to_string())?;
            q.query_row([id], |r| r.get::<_, Option<String>>(0))
                .optional()
                .map_err(|e| e.to_string())?
        };
        Ok(v.flatten())
    }

    pub fn delete_extension_record(&self, id: &str) -> Result<(), String> {
        let c = self.lock()?;
        c.execute("DELETE FROM extension WHERE id=?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Remove launcher items and pocket entries belonging to a package. Returns item count.
    pub fn remove_extension_items(&self, pkg_id: &str) -> Result<usize, String> {
        let c = self.lock()?;
        let pat = format!("skext://{pkg_id}#%");
        let rows: Vec<(i64, Option<i64>)> = {
            let mut q = c
                .prepare(
                    "SELECT i.id, (SELECT pocket_id FROM pocket_entry WHERE item_id = i.id)
                     FROM item i WHERE i.kind='工具' AND i.target LIKE ?1",
                )
                .map_err(|e| e.to_string())?;
            let rows = q
                .query_map([pat.as_str()], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, Option<i64>>(1)?))
                })
                .map_err(|e| e.to_string())?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        };
        let ids: Vec<i64> = rows.iter().map(|(id, _)| *id).collect();
        let pockets_touched: std::collections::HashSet<i64> =
            rows.iter().filter_map(|(_, p)| *p).collect();
        for id in &ids {
            c.execute("DELETE FROM pocket_entry WHERE item_id=?1", [id])
                .map_err(|e| e.to_string())?;
            c.execute("DELETE FROM item WHERE id=?1", [id])
                .map_err(|e| e.to_string())?;
        }
        // One package = one pocket: a pocket that only held this package's
        // tools is now empty and should go away with the package. Pockets the
        // user filled with other things are left alone.
        for pid in pockets_touched {
            let left: i64 = c
                .query_row(
                    "SELECT COUNT(*) FROM pocket_entry WHERE pocket_id=?1",
                    [pid],
                    |r| r.get(0),
                )
                .map_err(|e| e.to_string())?;
            if left == 0 {
                // Alias tiles in other categories point at this pocket by target.
                let target: Option<String> = c
                    .query_row("SELECT target FROM item WHERE id=?1", [pid], |r| r.get(0))
                    .optional()
                    .map_err(|e| e.to_string())?;
                if let Some(target) = target {
                    c.execute(
                        "DELETE FROM item WHERE kind='收纳格' AND target=?1 AND id<>?2",
                        params![target, pid],
                    )
                    .map_err(|e| e.to_string())?;
                }
                c.execute("DELETE FROM item WHERE id=?1 AND kind='收纳格'", [pid])
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(ids.len())
    }

    /// pkg id → tool ids that currently have a launcher item.
    pub fn extension_placed_tools(
        &self,
    ) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
        let c = self.lock()?;
        let mut q = c
            .prepare("SELECT target FROM item WHERE kind='工具' AND target LIKE 'skext://%'")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let mut out: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for t in rows {
            if let Some(rest) = t.strip_prefix("skext://") {
                if let Some((pkg, tool)) = rest.split_once('#') {
                    out.entry(pkg.to_string())
                        .or_default()
                        .push(tool.to_string());
                }
            }
        }
        Ok(out)
    }

    /// pkg id → categories its pocket is shown in (owner first, then aliases).
    /// The pocket is matched by the package's tools: every tool item sits in
    /// exactly one pocket, and that pocket's owner tile carries the name.
    pub fn extension_pocket_categories(
        &self,
    ) -> Result<std::collections::HashMap<String, Vec<String>>, String> {
        let items = self.list()?;
        let mut owner_of_tool: std::collections::HashMap<i64, i64> =
            std::collections::HashMap::new();
        {
            let c = self.lock()?;
            let mut q = c
                .prepare("SELECT item_id, pocket_id FROM pocket_entry")
                .map_err(|e| e.to_string())?;
            let rows = q
                .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (item_id, pocket_id) = row.map_err(|e| e.to_string())?;
                owner_of_tool.insert(item_id, pocket_id);
            }
        }
        let mut out: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for item in items.iter().filter(|i| i.kind == "工具") {
            let Some(rest) = item.target.strip_prefix("skext://") else {
                continue;
            };
            let Some((pkg, _)) = rest.split_once('#') else {
                continue;
            };
            let Some(pocket_id) = owner_of_tool.get(&item.id) else {
                continue;
            };
            let entry = out.entry(pkg.to_string()).or_default();
            if entry.is_empty() {
                if let Some(owner) = items.iter().find(|i| i.id == *pocket_id) {
                    entry.push(owner.category.clone());
                    entry.extend(
                        items
                            .iter()
                            .filter(|a| {
                                a.kind == "收纳格" && a.id != owner.id && a.target == owner.target
                            })
                            .map(|a| a.category.clone()),
                    );
                }
            }
        }
        Ok(out)
    }

    pub fn export_backup_json(&self) -> Result<String, String> {
        let payload = BackupPayload {
            version: 1,
            exported_at: now(),
            items: self.list()?,
            settings: self.settings()?,
        };
        serde_json::to_string_pretty(&payload).map_err(|e| format!("序列化备份失败：{e}"))
    }
    pub fn import_backup_json(
        &self,
        raw: &str,
        safety_backup_path: String,
    ) -> Result<BackupRestoreSummary, String> {
        let payload: BackupPayload =
            serde_json::from_str(raw).map_err(|e| format!("备份文件格式无效：{e}"))?;
        let c = self.lock()?;
        let mut restored_items = 0usize;
        let mut skipped_items = 0usize;
        for item in payload.items {
            let name = item.name.trim();
            let target = item.target.trim();
            let category = item.category.trim();
            if name.is_empty()
                || name.chars().count() > 180
                || target.is_empty()
                || target.len() > 4096
                || !["文件", "文件夹", "网址"].contains(&item.kind.as_str())
                || category.is_empty()
                || category.chars().count() > 40
            {
                skipped_items += 1;
                continue;
            }
            match c.execute(
                "INSERT INTO item(name,target,category,kind,created_at,last_launched,custom_icon,cover_image,run_as_admin) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                params![
                    name,
                    target,
                    category,
                    item.kind,
                    if item.created_at > 0 { item.created_at } else { now() },
                    item.last_launched,
                    normalize_custom_icon(item.custom_icon.as_deref()).ok().flatten(),
                    normalize_cover_image(item.cover_image.as_deref()).ok().flatten(),
                    item.run_as_admin
                ],
            ) {
                Ok(_) => restored_items += 1,
                Err(_) => skipped_items += 1,
            }
        }
        let mut restored_settings = 0usize;
        for (key, value) in payload.settings {
            if !key.is_empty() && key.len() <= 80 && value.len() <= 8192 {
                if c.execute(
                    "INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                    params![key, value],
                )
                .is_ok()
                {
                    restored_settings += 1;
                }
            }
        }
        Ok(BackupRestoreSummary {
            restored_items,
            skipped_items,
            restored_settings,
            safety_backup_path,
        })
    }
}
