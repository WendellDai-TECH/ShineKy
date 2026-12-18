// ShineKy (闪启) - Windows Quick Launcher
// Copyright (C) 2026 Wendell Dai
// SPDX-License-Identifier: GPL-3.0-only

//! 收纳格 (Pocket): a launcher item of kind "收纳格" that groups other items.
//!
//! Membership lives in `pocket_entry`; the pocket itself is an ordinary `item`
//! row whose `target` is `pocket://<id>`. Members keep their own `category`
//! but are excluded from every flat list (see 设计方案 §6.1), so moving or
//! deleting a category never hides pocket contents.

use serde::Serialize;
use tauri::State;

use crate::store::{self, Store};

#[derive(Debug, Clone, Serialize)]
pub struct Pocket {
    /// The `item.id` of the pocket row itself.
    pub id: i64,
    pub name: String,
    pub category: String,
    pub icon: Option<String>,
    pub entries: Vec<store::Item>,
    /// Other categories this pocket is also shown in (alias tiles pointing at
    /// the same `pocket://<id>`).
    pub also_in: Vec<String>,
}

/// True for the row that *owns* the pocket (its target is its own id). Alias
/// tiles in other categories point at the owner and are not pockets themselves.
pub fn is_pocket_owner(item: &store::Item) -> bool {
    item.kind == "收纳格" && item.target == format!("pocket://{}", item.id)
}

#[tauri::command]
pub fn pocket_create(
    name: String,
    category: String,
    item_ids: Vec<i64>,
    state: State<'_, Store>,
) -> Result<Pocket, String> {
    pocket_create_in(&state, &name, &category, &item_ids)
}

/// Create a pocket that takes the sort slot of `anchor`.
#[tauri::command]
pub fn pocket_create_at(
    name: String,
    category: String,
    item_ids: Vec<i64>,
    anchor: Option<i64>,
    state: State<'_, Store>,
) -> Result<Pocket, String> {
    pocket_create_at_in(&state, &name, &category, &item_ids, anchor)
}

/// Store-level implementation of [`pocket_create`] (usable without a Tauri
/// `State`, e.g. from tests and from the store's "place tools" command).
pub fn pocket_create_in(
    state: &Store,
    name: &str,
    category: &str,
    item_ids: &[i64],
) -> Result<Pocket, String> {
    pocket_create_at_in(state, name, category, item_ids, None)
}

/// Same as [`pocket_create_in`], but the new pocket takes the sort position of
/// `anchor` (the icon that was dropped onto) instead of the front of the list.
pub fn pocket_create_at_in(
    state: &Store,
    name: &str,
    category: &str,
    item_ids: &[i64],
    anchor: Option<i64>,
) -> Result<Pocket, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err("收纳格名称不能为空，且需少于 60 字".into());
    }
    let category = if category.trim().is_empty() {
        "常用收藏".to_string()
    } else {
        category.trim().to_string()
    };
    // A pocket must not contain another pocket (no nesting, by design).
    for id in item_ids {
        let item = state.by_id(*id)?.ok_or("条目已不存在")?;
        if item.kind == "收纳格" {
            return Err("收纳格不能嵌套另一个收纳格".into());
        }
    }
    let pocket = state.add_item_raw(name, "pocket://pending", "收纳格", &category)?;
    let target = format!("pocket://{}", pocket.id);
    state.update_target_only(pocket.id, &target)?;
    let mut order = 0i64;
    for id in item_ids {
        state.pocket_add(pocket.id, *id, order)?;
        order += 1;
    }
    if let Some(anchor_id) = anchor {
        let _ = state.move_item_to_anchor(pocket.id, anchor_id);
    }
    pocket_by_id_in(state, pocket.id)
}

#[tauri::command]
pub fn pocket_list(state: State<'_, Store>) -> Result<Vec<Pocket>, String> {
    let mut out = Vec::new();
    for item in state.list()?.into_iter().filter(|i| is_pocket_owner(i)) {
        out.push(pocket_by_id_in(&state, item.id)?);
    }
    Ok(out)
}

/// Show an existing pocket in another category. Creates an alias tile that
/// points at the same `pocket://<id>`, so the pocket has one body but can sit
/// on several category boards. Returns the alias tile.
#[tauri::command]
pub fn pocket_add_to_category(
    pocket_id: i64,
    category: String,
    state: State<'_, Store>,
) -> Result<store::Item, String> {
    pocket_add_to_category_in(&state, pocket_id, &category)
}

pub fn pocket_add_to_category_in(
    state: &Store,
    pocket_id: i64,
    category: &str,
) -> Result<store::Item, String> {
    let owner = state
        .by_id(pocket_id)?
        .ok_or("收纳格已不存在")?;
    if !is_pocket_owner(&owner) {
        return Err("该条目不是收纳格".into());
    }
    let category = if category.trim().is_empty() {
        "常用收藏"
    } else {
        category.trim()
    };
    // One tile per category: idempotent.
    if let Some(existing) = state
        .list()?
        .into_iter()
        .find(|i| i.kind == "收纳格" && i.target == owner.target && i.category == category)
    {
        return Ok(existing);
    }
    state.add_with_cover_and_kind(
        &owner.name,
        &owner.target,
        "收纳格",
        category,
        owner.custom_icon.as_deref(),
        None,
    )
}

#[tauri::command]
pub fn pocket_entries(pocket_id: i64, state: State<'_, Store>) -> Result<Vec<store::Item>, String> {
    ensure_pocket(pocket_id, &state)?;
    state.pocket_entries(pocket_id)
}

#[tauri::command]
pub fn pocket_add(
    pocket_id: i64,
    item_id: i64,
    position: Option<i64>,
    state: State<'_, Store>,
) -> Result<Vec<store::Item>, String> {
    ensure_pocket(pocket_id, &state)?;
    let item = state.by_id(item_id)?.ok_or("条目已不存在")?;
    if item.kind == "收纳格" {
        return Err("收纳格不能嵌套另一个收纳格".into());
    }
    if state.pocket_owner(item_id)? == Some(pocket_id) {
        return state.pocket_entries(pocket_id);
    }
    // Remove from any other pocket first (an item lives in at most one pocket).
    state.pocket_remove_everywhere(item_id)?;
    let pos = position.unwrap_or_else(|| state.pocket_len(pocket_id).unwrap_or(0) as i64);
    state.pocket_add(pocket_id, item_id, pos)?;
    state.pocket_renormalize(pocket_id)?;
    state.pocket_entries(pocket_id)
}

#[tauri::command]
pub fn pocket_remove(
    pocket_id: i64,
    item_id: i64,
    state: State<'_, Store>,
) -> Result<Vec<store::Item>, String> {
    ensure_pocket(pocket_id, &state)?;
    state.pocket_remove(pocket_id, item_id)?;
    state.pocket_renormalize(pocket_id)?;
    state.pocket_entries(pocket_id)
}

#[tauri::command]
pub fn pocket_reorder(
    pocket_id: i64,
    item_ids: Vec<i64>,
    state: State<'_, Store>,
) -> Result<(), String> {
    ensure_pocket(pocket_id, &state)?;
    state.pocket_reorder(pocket_id, &item_ids)
}

/// Dissolve: `keep` moves members back to the pocket's category, `delete` removes them.
#[tauri::command]
pub fn pocket_dissolve(
    pocket_id: i64,
    mode: String,
    state: State<'_, Store>,
) -> Result<usize, String> {
    pocket_dissolve_in(&state, pocket_id, &mode)
}

pub fn pocket_dissolve_in(state: &Store, pocket_id: i64, mode: &str) -> Result<usize, String> {
    let pocket = ensure_pocket(pocket_id, state)?;
    let members = state.pocket_entries(pocket_id)?;
    let n = members.len();
    if mode == "delete" {
        for m in &members {
            state.remove(m.id)?;
        }
    } else {
        for m in &members {
            state.update_category_only(m.id, &pocket.category)?;
        }
    }
    state.pocket_clear(pocket_id)?;
    // Alias tiles in other categories go with the pocket.
    for alias in state
        .list()?
        .into_iter()
        .filter(|i| i.kind == "收纳格" && i.id != pocket_id && i.target == format!("pocket://{pocket_id}"))
    {
        state.remove(alias.id)?;
    }
    state.remove(pocket_id)?;
    Ok(n)
}

/// Move a member out of its pocket onto a category (drag from drawer to sidebar).
#[tauri::command]
pub fn pocket_move_out(
    pocket_id: i64,
    item_id: i64,
    category: String,
    state: State<'_, Store>,
) -> Result<(), String> {
    ensure_pocket(pocket_id, &state)?;
    state.pocket_remove(pocket_id, item_id)?;
    state.update_category_only(item_id, &category)
}

#[tauri::command]
pub fn pocket_member_ids(state: State<'_, Store>) -> Result<Vec<i64>, String> {
    state.pocket_all_members()
}

fn ensure_pocket(id: i64, state: &Store) -> Result<store::Item, String> {
    let item = state.by_id(id)?.ok_or("收纳格已不存在")?;
    if item.kind != "收纳格" {
        return Err("该条目不是收纳格".into());
    }
    Ok(item)
}

pub fn pocket_by_id_in(state: &Store, id: i64) -> Result<Pocket, String> {
    let item = state.by_id(id)?.ok_or("收纳格已不存在")?;
    let items = state.list()?;
    // Members are loaded straight from the store, so unlike `list_items`
    // their `icon` is still empty. Resolve it here too, otherwise an icon
    // that looks right on the board turns into a generic glyph once it is
    // put into a folder.
    let mut entries = state.pocket_entries(id)?;
    for entry in &mut entries {
        entry.icon = entry
            .custom_icon
            .clone()
            .or_else(|| crate::icon::resolve_item_icon(&entry.kind, &entry.target));
    }
    Ok(Pocket {
        entries,
        id: item.id,
        name: item.name,
        category: item.category,
        icon: item.custom_icon.clone(),
        also_in: items
            .iter()
            .filter(|a| a.kind == "收纳格" && a.id != id && a.target == item.target)
            .map(|a| a.category.clone())
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Store {
        let dir = tempfile::tempdir().unwrap();
        Store::at(dir.path().join("pockets.db")).unwrap()
    }

    #[test]
    fn create_add_remove_and_list_members() {
        let s = fresh();
        let a = s.add("A", "C:/a.exe", "文件", "常用收藏").unwrap();
        let b = s.add("B", "C:/b.exe", "文件", "常用收藏").unwrap();
        let p = s
            .add_item_raw("项目", "pocket://pending", "收纳格", "常用收藏")
            .unwrap();
        assert!(s.pocket_add(p.id, a.id, 0).is_ok());
        assert!(s.pocket_add(p.id, b.id, 1).is_ok());
        let members = s.pocket_entries(p.id).unwrap();
        assert_eq!(
            members.iter().map(|m| m.id).collect::<Vec<_>>(),
            vec![a.id, b.id]
        );
        assert_eq!(s.pocket_owner(a.id).unwrap(), Some(p.id));
        assert!(s.pocket_remove(p.id, a.id).is_ok());
        assert_eq!(s.pocket_entries(p.id).unwrap().len(), 1);
        assert_eq!(s.pocket_all_members().unwrap(), vec![b.id]);
    }

    #[test]
    fn reorder_and_renormalize_compact() {
        let s = fresh();
        let a = s.add("A", "C:/a.exe", "文件", "c").unwrap();
        let b = s.add("B", "C:/b.exe", "文件", "c").unwrap();
        let c = s.add("C", "C:/c.exe", "文件", "c").unwrap();
        let p = s
            .add_item_raw("p", "pocket://pending", "收纳格", "c")
            .unwrap();
        for (i, x) in [a.id, b.id, c.id].iter().enumerate() {
            s.pocket_add(p.id, *x, i as i64).unwrap();
        }
        s.pocket_reorder(p.id, &[c.id, a.id, b.id]).unwrap();
        let ids: Vec<i64> = s
            .pocket_entries(p.id)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, vec![c.id, a.id, b.id]);
        s.pocket_remove(p.id, a.id).unwrap();
        s.pocket_renormalize(p.id).unwrap();
        let ids: Vec<i64> = s
            .pocket_entries(p.id)
            .unwrap()
            .into_iter()
            .map(|m| m.id)
            .collect();
        assert_eq!(ids, vec![c.id, b.id]);
    }

    #[test]
    fn removing_item_cascades_membership() {
        let s = fresh();
        let a = s.add("A", "C:/a.exe", "文件", "c").unwrap();
        let p = s
            .add_item_raw("p", "pocket://pending", "收纳格", "c")
            .unwrap();
        s.pocket_add(p.id, a.id, 0).unwrap();
        s.remove(a.id).unwrap();
        assert!(s.pocket_entries(p.id).unwrap().is_empty());
    }
}
