use crate::ai::{default_api_configs, default_cli_configs, pricing};
use crate::constants::{
    DEFAULT_LONG_PRESS_MS, DEFAULT_PASTE_DELAY_MS, DEFAULT_STRUCTURING_SYSTEM_PROMPT,
};
use crate::models::{
    AppSettings, Basket, BasketItem, BasketWithItems, ExecutionRecord, ModelCostBreakdown,
    PaletteId, ProviderCostBreakdown, ScratResult, Template, ThemeMode, UsageSummary,
};
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::PathBuf;
use std::sync::Mutex;
use uuid::Uuid;

pub struct Database {
    conn: Mutex<Connection>,
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn default_settings() -> AppSettings {
    AppSettings {
        language: "fr".into(),
        onboarding_completed: false,
        theme_mode: ThemeMode::Dark,
        primary_color: PaletteId::Green,
        secondary_color: PaletteId::Slate,
        long_press_threshold_ms: DEFAULT_LONG_PRESS_MS,
        paste_delay_ms: DEFAULT_PASTE_DELAY_MS,
        overlay_shortcut: "Alt+Space".into(),
        include_screenshots: true,
        auto_open_annotation_editor: false,
        auto_structure_before_paste: false,
        output_format: "Markdown".into(),
        structuring_system_prompt: DEFAULT_STRUCTURING_SYSTEM_PROMPT.into(),
        primary_engine: None,
        structuring_engine: None,
        fallback_engine: None,
        monthly_token_quota: 0,
        cli_configs: default_cli_configs(),
        api_configs: default_api_configs(),
    }
}

impl Database {
    pub fn open(db_path: PathBuf) -> ScratResult<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            ",
        )?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.init_schema()?;
        db.ensure_active_basket()?;
        Ok(db)
    }

    fn init_schema(&self) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS baskets (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                prompt TEXT NOT NULL DEFAULT '',
                structured_content TEXT,
                active_view TEXT NOT NULL DEFAULT 'raw',
                is_active INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                deleted_at TEXT,
                sync_version INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS basket_items (
                id TEXT PRIMARY KEY,
                basket_id TEXT NOT NULL,
                item_type TEXT NOT NULL,
                title TEXT NOT NULL,
                content TEXT NOT NULL DEFAULT '',
                source_tag TEXT,
                file_path TEXT,
                original_image_path TEXT,
                annotated_image_path TEXT,
                annotations_json TEXT,
                caption TEXT,
                sort_order INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                deleted_at TEXT,
                sync_version INTEGER NOT NULL DEFAULT 1,
                FOREIGN KEY (basket_id) REFERENCES baskets(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS templates (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'prompt',
                content TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                deleted_at TEXT,
                sync_version INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS execution_history (
                id TEXT PRIMARY KEY,
                basket_id TEXT,
                mode TEXT NOT NULL,
                engine_type TEXT NOT NULL,
                engine_id TEXT NOT NULL,
                model TEXT NOT NULL,
                fallback_used INTEGER NOT NULL DEFAULT 0,
                prompt_preview TEXT NOT NULL,
                output_content TEXT NOT NULL,
                status TEXT NOT NULL,
                error_message TEXT,
                estimated_tokens INTEGER NOT NULL DEFAULT 0,
                input_tokens INTEGER NOT NULL DEFAULT 0,
                output_tokens INTEGER NOT NULL DEFAULT 0,
                cost_usd REAL NOT NULL DEFAULT 0.0,
                duration_ms INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS usage_logs (
                id TEXT PRIMARY KEY,
                engine_type TEXT NOT NULL,
                engine_id TEXT NOT NULL,
                model TEXT NOT NULL,
                mode TEXT NOT NULL,
                estimated_tokens INTEGER NOT NULL DEFAULT 0,
                input_tokens INTEGER NOT NULL DEFAULT 0,
                output_tokens INTEGER NOT NULL DEFAULT 0,
                cost_usd REAL NOT NULL DEFAULT 0.0,
                created_at TEXT NOT NULL
            );
            ",
        )?;

        for table in ["execution_history", "usage_logs"] {
            let mut cols = std::collections::HashSet::new();
            {
                let mut stmt = conn.prepare(&format!("PRAGMA table_info({})", table))?;
                let mut rows = stmt.query([])?;
                while let Some(row) = rows.next()? {
                    cols.insert(row.get::<_, String>(1)?);
                }
            }
            if !cols.contains("input_tokens") {
                conn.execute(
                    &format!("ALTER TABLE {} ADD COLUMN input_tokens INTEGER NOT NULL DEFAULT 0", table),
                    [],
                )?;
            }
            if !cols.contains("output_tokens") {
                conn.execute(
                    &format!("ALTER TABLE {} ADD COLUMN output_tokens INTEGER NOT NULL DEFAULT 0", table),
                    [],
                )?;
            }
            if !cols.contains("cost_usd") {
                conn.execute(
                    &format!("ALTER TABLE {} ADD COLUMN cost_usd REAL NOT NULL DEFAULT 0.0", table),
                    [],
                )?;
            }
        }

        // Backfill legacy API usage rows with approximate 70/30 split & public pricing
        let legacy_rows: Vec<(String, String, String, String, i64)> = {
            let mut stmt = conn.prepare(
                "SELECT id, engine_type, engine_id, model, estimated_tokens
                 FROM usage_logs
                 WHERE engine_type = 'api' AND cost_usd = 0.0 AND estimated_tokens > 0
                   AND input_tokens = 0 AND output_tokens = 0",
            )?;
            let mapped = stmt.query_map([], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?;
            let mut out = Vec::new();
            for item in mapped {
                out.push(item?);
            }
            out
        };
        for (id, etype, eid, model, est) in legacy_rows {
            let in_tok = (est * 7) / 10;
            let out_tok = (est - in_tok).max(0);
            let cost = pricing::estimate_cost_usd(&etype, &eid, &model, in_tok, out_tok);
            let _ = conn.execute(
                "UPDATE usage_logs SET input_tokens = ?1, output_tokens = ?2, cost_usd = ?3 WHERE id = ?4",
                params![in_tok, out_tok, cost, id],
            );
        }

        Ok(())
    }

    pub fn ensure_active_basket(&self) -> ScratResult<Basket> {
        let conn = self.conn.lock().unwrap();
        let existing: Option<Basket> = conn
            .query_row(
                "SELECT id, title, prompt, structured_content, active_view, is_active, created_at, updated_at, sync_version
                 FROM baskets WHERE is_active = 1 AND deleted_at IS NULL LIMIT 1",
                [],
                |row| {
                    Ok(Basket {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        prompt: row.get(2)?,
                        structured_content: row.get(3)?,
                        active_view: row.get(4)?,
                        is_active: row.get::<_, i64>(5)? != 0,
                        created_at: row.get(6)?,
                        updated_at: row.get(7)?,
                        sync_version: row.get(8)?,
                    })
                },
            )
            .optional()?;

        if let Some(b) = existing {
            return Ok(b);
        }

        let id = Uuid::new_v4().to_string();
        let now = now_iso();
        conn.execute(
            "INSERT INTO baskets (id, title, prompt, structured_content, active_view, is_active, created_at, updated_at, sync_version)
             VALUES (?1, ?2, '', NULL, 'raw', 1, ?3, ?4, 1)",
            params![id, "Panier actif", now, now],
        )?;
        Ok(Basket {
            id,
            title: "Panier actif".into(),
            prompt: String::new(),
            structured_content: None,
            active_view: "raw".into(),
            is_active: true,
            created_at: now.clone(),
            updated_at: now,
            sync_version: 1,
        })
    }

    fn fetch_items_for_basket(conn: &Connection, basket_id: &str) -> ScratResult<Vec<BasketItem>> {
        let mut stmt = conn.prepare(
            "SELECT id, basket_id, item_type, title, content, source_tag, file_path,
                    original_image_path, annotated_image_path, annotations_json, caption,
                    sort_order, created_at, updated_at, sync_version
             FROM basket_items
             WHERE basket_id = ?1 AND deleted_at IS NULL
             ORDER BY sort_order ASC, created_at ASC",
        )?;
        let rows = stmt.query_map(params![basket_id], |row| {
            Ok(BasketItem {
                id: row.get(0)?,
                basket_id: row.get(1)?,
                item_type: row.get(2)?,
                title: row.get(3)?,
                content: row.get(4)?,
                source_tag: row.get(5)?,
                file_path: row.get(6)?,
                original_image_path: row.get(7)?,
                annotated_image_path: row.get(8)?,
                annotations_json: row.get(9)?,
                caption: row.get(10)?,
                sort_order: row.get(11)?,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
                sync_version: row.get(14)?,
            })
        })?;
        let mut items = Vec::new();
        for item in rows {
            items.push(item?);
        }
        Ok(items)
    }

    pub fn get_active_basket(&self) -> ScratResult<BasketWithItems> {
        let basket = self.ensure_active_basket()?;
        let conn = self.conn.lock().unwrap();
        let items = Self::fetch_items_for_basket(&conn, &basket.id)?;
        Ok(BasketWithItems { basket, items })
    }

    pub fn update_active_basket_meta(
        &self,
        prompt: Option<String>,
        structured_content: Option<Option<String>>,
        active_view: Option<String>,
        title: Option<String>,
    ) -> ScratResult<BasketWithItems> {
        let active = self.ensure_active_basket()?;
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        if let Some(p) = prompt {
            conn.execute(
                "UPDATE baskets SET prompt = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![p, now, active.id],
            )?;
        }
        if let Some(sc) = structured_content {
            conn.execute(
                "UPDATE baskets SET structured_content = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![sc, now, active.id],
            )?;
        }
        if let Some(av) = active_view {
            conn.execute(
                "UPDATE baskets SET active_view = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![av, now, active.id],
            )?;
        }
        if let Some(t) = title {
            conn.execute(
                "UPDATE baskets SET title = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![t, now, active.id],
            )?;
        }
        drop(conn);
        self.get_active_basket()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_basket_item(
        &self,
        item_type: String,
        title: String,
        content: String,
        source_tag: Option<String>,
        file_path: Option<String>,
        original_image_path: Option<String>,
        caption: Option<String>,
    ) -> ScratResult<BasketItem> {
        let active = self.ensure_active_basket()?;
        let conn = self.conn.lock().unwrap();
        let max_order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), -1) FROM basket_items WHERE basket_id = ?1 AND deleted_at IS NULL",
                params![active.id],
                |r| r.get(0),
            )
            .unwrap_or(-1);
        let id = Uuid::new_v4().to_string();
        let now = now_iso();
        let sort_order = max_order + 1;
        conn.execute(
            "INSERT INTO basket_items (
                id, basket_id, item_type, title, content, source_tag, file_path,
                original_image_path, annotated_image_path, annotations_json, caption,
                sort_order, created_at, updated_at, sync_version
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, NULL, ?9, ?10, ?11, ?12, 1)",
            params![
                id,
                active.id,
                item_type,
                title,
                content,
                source_tag,
                file_path,
                original_image_path,
                caption,
                sort_order,
                now,
                now
            ],
        )?;
        Ok(BasketItem {
            id,
            basket_id: active.id,
            item_type,
            title,
            content,
            source_tag,
            file_path,
            original_image_path,
            annotated_image_path: None,
            annotations_json: None,
            caption,
            sort_order,
            created_at: now.clone(),
            updated_at: now,
            sync_version: 1,
        })
    }

    pub fn update_basket_item(
        &self,
        item_id: &str,
        title: Option<String>,
        content: Option<String>,
        source_tag: Option<Option<String>>,
        caption: Option<Option<String>>,
    ) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        if let Some(t) = title {
            conn.execute(
                "UPDATE basket_items SET title = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![t, now, item_id],
            )?;
        }
        if let Some(c) = content {
            conn.execute(
                "UPDATE basket_items SET content = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![c, now, item_id],
            )?;
        }
        if let Some(st) = source_tag {
            conn.execute(
                "UPDATE basket_items SET source_tag = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![st, now, item_id],
            )?;
        }
        if let Some(cap) = caption {
            conn.execute(
                "UPDATE basket_items SET caption = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3",
                params![cap, now, item_id],
            )?;
        }
        Ok(())
    }

    pub fn update_item_annotations(
        &self,
        item_id: &str,
        annotated_image_path: String,
        annotations_json: String,
        caption: Option<String>,
    ) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            "UPDATE basket_items
             SET annotated_image_path = ?1, annotations_json = ?2, caption = COALESCE(?3, caption),
                 updated_at = ?4, sync_version = sync_version + 1
             WHERE id = ?5",
            params![annotated_image_path, annotations_json, caption, now, item_id],
        )?;
        Ok(())
    }

    pub fn delete_basket_item(&self, item_id: &str) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            "UPDATE basket_items SET deleted_at = ?1, updated_at = ?1, sync_version = sync_version + 1 WHERE id = ?2",
            params![now, item_id],
        )?;
        Ok(())
    }

    pub fn reorder_basket_items(&self, ordered_ids: &[String]) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        for (idx, item_id) in ordered_ids.iter().enumerate() {
            conn.execute(
                "UPDATE basket_items SET sort_order = ?1, updated_at = ?2 WHERE id = ?3",
                params![idx as i64, now, item_id],
            )?;
        }
        Ok(())
    }

    pub fn clear_active_basket(&self) -> ScratResult<BasketWithItems> {
        let active = self.ensure_active_basket()?;
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            "UPDATE basket_items SET deleted_at = ?1, updated_at = ?1 WHERE basket_id = ?2 AND deleted_at IS NULL",
            params![now, active.id],
        )?;
        conn.execute(
            "UPDATE baskets SET prompt = '', structured_content = NULL, active_view = 'raw', updated_at = ?1, sync_version = sync_version + 1 WHERE id = ?2",
            params![now, active.id],
        )?;
        drop(conn);
        self.get_active_basket()
    }

    pub fn start_new_chat(&self) -> ScratResult<BasketWithItems> {
        let current = self.get_active_basket()?;
        let has_content = !current.items.is_empty()
            || !current.basket.prompt.trim().is_empty()
            || !current
                .basket
                .structured_content
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty();

        if has_content {
            let title: String = if !current.basket.prompt.trim().is_empty() {
                current.basket.prompt.trim().chars().take(48).collect()
            } else if let Some(first) = current.items.first() {
                first.title.chars().take(48).collect()
            } else {
                "Session".to_string()
            };

            let is_duplicate = {
                let conn = self.conn.lock().unwrap();
                let count: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM baskets
                         WHERE is_active = 0 AND deleted_at IS NULL
                           AND title = ?1 AND prompt = ?2
                           AND COALESCE(structured_content, '') = ?3",
                        params![
                            title,
                            current.basket.prompt,
                            current.basket.structured_content.as_deref().unwrap_or("")
                        ],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                count > 0
            };

            if !is_duplicate {
                let _ = self.save_active_basket_snapshot(title);
            }
        }
        self.clear_active_basket()
    }

    pub fn save_active_basket_snapshot(&self, title: String) -> ScratResult<Basket> {
        let active = self.get_active_basket()?;
        let conn = self.conn.lock().unwrap();
        let snapshot_id = Uuid::new_v4().to_string();
        let now = now_iso();
        conn.execute(
            "INSERT INTO baskets (id, title, prompt, structured_content, active_view, is_active, created_at, updated_at, sync_version)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?6, 1)",
            params![
                snapshot_id,
                title,
                active.basket.prompt,
                active.basket.structured_content,
                active.basket.active_view,
                now
            ],
        )?;
        for item in &active.items {
            let new_item_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO basket_items (
                    id, basket_id, item_type, title, content, source_tag, file_path,
                    original_image_path, annotated_image_path, annotations_json, caption,
                    sort_order, created_at, updated_at, sync_version
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13, 1)",
                params![
                    new_item_id,
                    snapshot_id,
                    item.item_type,
                    item.title,
                    item.content,
                    item.source_tag,
                    item.file_path,
                    item.original_image_path,
                    item.annotated_image_path,
                    item.annotations_json,
                    item.caption,
                    item.sort_order,
                    now
                ],
            )?;
        }
        Ok(Basket {
            id: snapshot_id,
            title,
            prompt: active.basket.prompt,
            structured_content: active.basket.structured_content,
            active_view: active.basket.active_view,
            is_active: false,
            created_at: now.clone(),
            updated_at: now,
            sync_version: 1,
        })
    }

    pub fn list_saved_baskets(&self) -> ScratResult<Vec<BasketWithItems>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, title, prompt, structured_content, active_view, is_active, created_at, updated_at, sync_version
             FROM baskets
             WHERE is_active = 0 AND deleted_at IS NULL
             ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Basket {
                id: row.get(0)?,
                title: row.get(1)?,
                prompt: row.get(2)?,
                structured_content: row.get(3)?,
                active_view: row.get(4)?,
                is_active: false,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
                sync_version: row.get(8)?,
            })
        })?;
        let mut result = Vec::new();
        for b in rows {
            let basket = b?;
            let items = Self::fetch_items_for_basket(&conn, &basket.id)?;
            result.push(BasketWithItems { basket, items });
        }
        Ok(result)
    }

    pub fn restore_saved_basket(&self, saved_basket_id: &str) -> ScratResult<BasketWithItems> {
        let active = self.ensure_active_basket()?;
        let conn = self.conn.lock().unwrap();
        let saved: Basket = conn.query_row(
            "SELECT id, title, prompt, structured_content, active_view, is_active, created_at, updated_at, sync_version
             FROM baskets WHERE id = ?1 AND deleted_at IS NULL",
            params![saved_basket_id],
            |row| {
                Ok(Basket {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    prompt: row.get(2)?,
                    structured_content: row.get(3)?,
                    active_view: row.get(4)?,
                    is_active: false,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                    sync_version: row.get(8)?,
                })
            },
        )?;
        let saved_items = Self::fetch_items_for_basket(&conn, &saved.id)?;
        let now = now_iso();
        conn.execute(
            "UPDATE basket_items SET deleted_at = ?1, updated_at = ?1 WHERE basket_id = ?2 AND deleted_at IS NULL",
            params![now, active.id],
        )?;
        conn.execute(
            "UPDATE baskets SET prompt = ?1, structured_content = ?2, active_view = ?3, updated_at = ?4, sync_version = sync_version + 1 WHERE id = ?5",
            params![saved.prompt, saved.structured_content, saved.active_view, now, active.id],
        )?;
        for item in &saved_items {
            let new_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO basket_items (
                    id, basket_id, item_type, title, content, source_tag, file_path,
                    original_image_path, annotated_image_path, annotations_json, caption,
                    sort_order, created_at, updated_at, sync_version
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13, 1)",
                params![
                    new_id,
                    active.id,
                    item.item_type,
                    item.title,
                    item.content,
                    item.source_tag,
                    item.file_path,
                    item.original_image_path,
                    item.annotated_image_path,
                    item.annotations_json,
                    item.caption,
                    item.sort_order,
                    now
                ],
            )?;
        }
        drop(conn);
        self.get_active_basket()
    }

    pub fn rename_saved_basket(&self, basket_id: &str, title: &str) -> ScratResult<()> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(crate::models::ScratError::Message(
                "Le titre ne peut pas être vide.".into(),
            ));
        }
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            "UPDATE baskets SET title = ?1, updated_at = ?2, sync_version = sync_version + 1 WHERE id = ?3 AND is_active = 0",
            params![trimmed, now, basket_id],
        )?;
        Ok(())
    }

    pub fn delete_saved_basket(&self, basket_id: &str) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            "UPDATE basket_items SET deleted_at = ?1, updated_at = ?1 WHERE basket_id = ?2",
            params![now, basket_id],
        )?;
        conn.execute(
            "UPDATE baskets SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2 AND is_active = 0",
            params![now, basket_id],
        )?;
        Ok(())
    }

    // Templates
    pub fn list_templates(&self) -> ScratResult<Vec<Template>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, category, content, created_at, updated_at, sync_version
             FROM templates WHERE deleted_at IS NULL ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Template {
                id: row.get(0)?,
                name: row.get(1)?,
                category: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
                sync_version: row.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn upsert_template(
        &self,
        id: Option<String>,
        name: String,
        category: String,
        content: String,
    ) -> ScratResult<Template> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        if let Some(tid) = id {
            conn.execute(
                "UPDATE templates SET name = ?1, category = ?2, content = ?3, updated_at = ?4, sync_version = sync_version + 1 WHERE id = ?5",
                params![name, category, content, now, tid],
            )?;
            let row = conn.query_row(
                "SELECT id, name, category, content, created_at, updated_at, sync_version FROM templates WHERE id = ?1",
                params![tid],
                |r| {
                    Ok(Template {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        category: r.get(2)?,
                        content: r.get(3)?,
                        created_at: r.get(4)?,
                        updated_at: r.get(5)?,
                        sync_version: r.get(6)?,
                    })
                },
            )?;
            Ok(row)
        } else {
            let tid = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO templates (id, name, category, content, created_at, updated_at, sync_version)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5, 1)",
                params![tid, name, category, content, now],
            )?;
            Ok(Template {
                id: tid,
                name,
                category,
                content,
                created_at: now.clone(),
                updated_at: now,
                sync_version: 1,
            })
        }
    }

    pub fn delete_template(&self, id: &str) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let now = now_iso();
        conn.execute(
            "UPDATE templates SET deleted_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    // Execution history & usage
    #[allow(clippy::too_many_arguments)]
    pub fn record_execution(
        &self,
        basket_id: Option<String>,
        mode: &str,
        engine_type: &str,
        engine_id: &str,
        model: &str,
        fallback_used: bool,
        prompt_preview: &str,
        output_content: &str,
        status: &str,
        error_message: Option<String>,
        input_tokens: i64,
        output_tokens: i64,
        cost_usd: f64,
        duration_ms: i64,
    ) -> ScratResult<ExecutionRecord> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = now_iso();
        let safe_in = input_tokens.max(0);
        let safe_out = output_tokens.max(0);
        let estimated_tokens = safe_in + safe_out;
        let safe_cost = if cost_usd.is_finite() && cost_usd > 0.0 {
            cost_usd
        } else {
            0.0
        };
        conn.execute(
            "INSERT INTO execution_history (
                id, basket_id, mode, engine_type, engine_id, model, fallback_used,
                prompt_preview, output_content, status, error_message,
                estimated_tokens, input_tokens, output_tokens, cost_usd, duration_ms, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            params![
                id,
                basket_id,
                mode,
                engine_type,
                engine_id,
                model,
                if fallback_used { 1 } else { 0 },
                prompt_preview,
                output_content,
                status,
                error_message,
                estimated_tokens,
                safe_in,
                safe_out,
                safe_cost,
                duration_ms,
                now
            ],
        )?;
        if status == "success" {
            let log_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO usage_logs (
                    id, engine_type, engine_id, model, mode,
                    estimated_tokens, input_tokens, output_tokens, cost_usd, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    log_id,
                    engine_type,
                    engine_id,
                    model,
                    mode,
                    estimated_tokens,
                    safe_in,
                    safe_out,
                    safe_cost,
                    now
                ],
            )?;
        }
        Ok(ExecutionRecord {
            id,
            basket_id,
            mode: mode.into(),
            engine_type: engine_type.into(),
            engine_id: engine_id.into(),
            model: model.into(),
            fallback_used,
            prompt_preview: prompt_preview.into(),
            output_content: output_content.into(),
            status: status.into(),
            error_message,
            estimated_tokens,
            input_tokens: safe_in,
            output_tokens: safe_out,
            cost_usd: safe_cost,
            duration_ms,
            created_at: now,
        })
    }

    pub fn list_execution_history(&self, limit: i64) -> ScratResult<Vec<ExecutionRecord>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, basket_id, mode, engine_type, engine_id, model, fallback_used,
                    prompt_preview, output_content, status, error_message,
                    estimated_tokens, input_tokens, output_tokens, cost_usd, duration_ms, created_at
             FROM execution_history ORDER BY created_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |r| {
            Ok(ExecutionRecord {
                id: r.get(0)?,
                basket_id: r.get(1)?,
                mode: r.get(2)?,
                engine_type: r.get(3)?,
                engine_id: r.get(4)?,
                model: r.get(5)?,
                fallback_used: r.get::<_, i64>(6)? != 0,
                prompt_preview: r.get(7)?,
                output_content: r.get(8)?,
                status: r.get(9)?,
                error_message: r.get(10)?,
                estimated_tokens: r.get(11)?,
                input_tokens: r.get(12)?,
                output_tokens: r.get(13)?,
                cost_usd: r.get(14)?,
                duration_ms: r.get(15)?,
                created_at: r.get(16)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn reset_usage_logs(&self) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM usage_logs", [])?;
        Ok(())
    }

    pub fn get_usage_summary(&self) -> ScratResult<UsageSummary> {
        let settings = self.get_settings()?;
        let resolve_provider_name = |engine_type: &str, engine_id: &str| -> String {
            if engine_type == "cli" {
                settings
                    .cli_configs
                    .iter()
                    .find(|c| c.id == engine_id)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| engine_id.to_string())
            } else {
                settings
                    .api_configs
                    .iter()
                    .find(|a| a.id == engine_id)
                    .map(|a| a.name.clone())
                    .unwrap_or_else(|| engine_id.to_string())
            }
        };

        let conn = self.conn.lock().unwrap();
        let today_like = format!("{}%", Utc::now().format("%Y-%m-%d"));
        let month_like = format!("{}%", Utc::now().format("%Y-%m"));

        let (today_requests, today_tokens, today_cost_usd): (i64, i64, f64) = conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(estimated_tokens), 0), COALESCE(SUM(cost_usd), 0.0)
                 FROM usage_logs WHERE created_at LIKE ?1",
                params![&today_like],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap_or((0, 0, 0.0));

        let (month_requests, month_tokens, month_cost_usd): (i64, i64, f64) = conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(estimated_tokens), 0), COALESCE(SUM(cost_usd), 0.0)
                 FROM usage_logs WHERE created_at LIKE ?1",
                params![&month_like],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap_or((0, 0, 0.0));

        let (total_requests, total_tokens, total_cost_usd): (i64, i64, f64) = conn
            .query_row(
                "SELECT COUNT(*), COALESCE(SUM(estimated_tokens), 0), COALESCE(SUM(cost_usd), 0.0)
                 FROM usage_logs",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap_or((0, 0, 0.0));

        let mut by_provider = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT engine_type, engine_id,
                        COUNT(*),
                        COALESCE(SUM(input_tokens), 0),
                        COALESCE(SUM(output_tokens), 0),
                        COALESCE(SUM(estimated_tokens), 0),
                        COALESCE(SUM(cost_usd), 0.0),
                        COALESCE(SUM(CASE WHEN created_at LIKE ?1 THEN cost_usd ELSE 0.0 END), 0.0)
                 FROM usage_logs
                 GROUP BY engine_type, engine_id
                 ORDER BY SUM(cost_usd) DESC, SUM(estimated_tokens) DESC",
            )?;
            let rows = stmt.query_map(params![&month_like], |r| {
                let engine_type: String = r.get(0)?;
                let engine_id: String = r.get(1)?;
                let provider_name = resolve_provider_name(&engine_type, &engine_id);
                Ok(ProviderCostBreakdown {
                    engine_type,
                    engine_id,
                    provider_name,
                    requests: r.get(2)?,
                    input_tokens: r.get(3)?,
                    output_tokens: r.get(4)?,
                    total_tokens: r.get(5)?,
                    total_cost_usd: r.get(6)?,
                    month_cost_usd: r.get(7)?,
                })
            })?;
            for r in rows {
                by_provider.push(r?);
            }
        }

        let mut by_model = Vec::new();
        {
            let mut stmt = conn.prepare(
                "SELECT engine_type, engine_id, model,
                        COUNT(*),
                        COALESCE(SUM(input_tokens), 0),
                        COALESCE(SUM(output_tokens), 0),
                        COALESCE(SUM(estimated_tokens), 0),
                        COALESCE(SUM(cost_usd), 0.0),
                        COALESCE(SUM(CASE WHEN created_at LIKE ?1 THEN cost_usd ELSE 0.0 END), 0.0)
                 FROM usage_logs
                 GROUP BY engine_type, engine_id, model
                 ORDER BY SUM(cost_usd) DESC, SUM(estimated_tokens) DESC",
            )?;
            let rows = stmt.query_map(params![&month_like], |r| {
                let engine_type: String = r.get(0)?;
                let engine_id: String = r.get(1)?;
                let provider_name = resolve_provider_name(&engine_type, &engine_id);
                Ok(ModelCostBreakdown {
                    engine_type,
                    engine_id,
                    provider_name,
                    model: r.get(2)?,
                    requests: r.get(3)?,
                    input_tokens: r.get(4)?,
                    output_tokens: r.get(5)?,
                    total_tokens: r.get(6)?,
                    total_cost_usd: r.get(7)?,
                    month_cost_usd: r.get(8)?,
                })
            })?;
            for r in rows {
                by_model.push(r?);
            }
        }

        Ok(UsageSummary {
            today_requests,
            today_tokens,
            today_cost_usd,
            month_requests,
            month_tokens,
            month_cost_usd,
            total_requests,
            total_tokens,
            total_cost_usd,
            monthly_quota: settings.monthly_token_quota,
            by_provider,
            by_model,
        })
    }

    // Settings (v2 key ensures clean Green/Dark-Slate defaults & onboarding trigger)
    pub fn get_settings(&self) -> ScratResult<AppSettings> {
        let conn = self.conn.lock().unwrap();
        let raw: Option<String> = conn
            .query_row(
                "SELECT value_json FROM settings WHERE key = 'app_settings_v2'",
                [],
                |r| r.get(0),
            )
            .optional()?;
        if let Some(json) = raw {
            if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&json) {
                for def_cli in default_cli_configs() {
                    if let Some(existing) = parsed.cli_configs.iter_mut().find(|c| c.id == def_cli.id) {
                        if existing.args_template.iter().any(|a| a.contains("{prompt}")) && !existing.use_stdin {
                            existing.args_template = def_cli.args_template;
                            existing.use_stdin = def_cli.use_stdin;
                        }
                    } else {
                        parsed.cli_configs.push(def_cli);
                    }
                }
                for def_api in default_api_configs() {
                    if let Some(existing) = parsed.api_configs.iter_mut().find(|a| a.id == def_api.id) {
                        if existing.id == "deepseek" && !existing.supports_vision {
                            existing.supports_vision = true;
                        }
                    } else {
                        parsed.api_configs.push(def_api);
                    }
                }
                // Upgrade legacy v1 default system prompt automatically if untouched
                if parsed
                    .structuring_system_prompt
                    .trim()
                    .starts_with("Tu es Scrat, un assistant spécialisé dans la structuration")
                {
                    parsed.structuring_system_prompt = DEFAULT_STRUCTURING_SYSTEM_PROMPT.into();
                }
                // Sanitize legacy CLI EngineRef where model was set to the binary command name
                for slot in [
                    &mut parsed.primary_engine,
                    &mut parsed.structuring_engine,
                    &mut parsed.fallback_engine,
                ] {
                    if let Some(ref mut er) = slot {
                        if er.engine_type == "cli" {
                            if let Some(cli_cfg) = parsed.cli_configs.iter().find(|c| c.id == er.engine_id) {
                                if er.model == cli_cfg.command || er.model == cli_cfg.name {
                                    er.model = cli_cfg.selected_model.clone();
                                }
                            }
                        }
                    }
                }
                return Ok(parsed);
            }
        }
        Ok(default_settings())
    }

    pub fn save_settings(&self, settings: &AppSettings) -> ScratResult<()> {
        let conn = self.conn.lock().unwrap();
        let json = serde_json::to_string(settings)?;
        let now = now_iso();
        conn.execute(
            "INSERT INTO settings (key, value_json, updated_at) VALUES ('app_settings_v2', ?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
            params![json, now],
        )?;
        Ok(())
    }
}
