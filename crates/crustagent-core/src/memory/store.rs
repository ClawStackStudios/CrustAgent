use rusqlite::{params, Connection, OptionalExtension};

use crate::error::CoreResult;
use crate::memory::store_row::{row_to_node, sanitize_fts_query, state_gain_str};
use crate::memory::types::{MemoryEdge, MemoryHit, MemoryNode};

pub struct MemoryStore<'a> {
    conn: &'a Connection,
}

impl<'a> MemoryStore<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    pub fn upsert_node(&self, node: &MemoryNode) -> CoreResult<()> {
        self.conn.execute(
            "INSERT INTO memory_nodes (
                id, workspace_id, conversation_id, tier, register, retrieval_state,
                source_origin, title, content, salience, valence, script_match,
                weight, pinned, woven_state, awaiting_condition,
                shaped_mechanism, shaped_breaks_if, shaped_tax,
                anchor_path, git_hash, first_observed_at, last_validated_at
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6,
                ?7, ?8, ?9, ?10, ?11, ?12,
                ?13, ?14, ?15, ?16,
                ?17, ?18, ?19,
                ?20, ?21, ?22, ?23
            )
            ON CONFLICT(id) DO UPDATE SET
                workspace_id = excluded.workspace_id,
                conversation_id = excluded.conversation_id,
                tier = excluded.tier,
                register = excluded.register,
                retrieval_state = excluded.retrieval_state,
                source_origin = excluded.source_origin,
                title = excluded.title,
                content = excluded.content,
                salience = excluded.salience,
                valence = excluded.valence,
                script_match = excluded.script_match,
                weight = excluded.weight,
                pinned = excluded.pinned,
                woven_state = excluded.woven_state,
                awaiting_condition = excluded.awaiting_condition,
                shaped_mechanism = excluded.shaped_mechanism,
                shaped_breaks_if = excluded.shaped_breaks_if,
                shaped_tax = excluded.shaped_tax,
                anchor_path = excluded.anchor_path,
                git_hash = excluded.git_hash,
                last_validated_at = excluded.last_validated_at",
            params![
                node.id,
                node.workspace_id,
                node.conversation_id,
                node.tier.as_str(),
                node.register.as_str(),
                node.retrieval_state.as_str(),
                node.source_origin.as_str(),
                node.title,
                node.content,
                node.salience.clamp(1, 3),
                node.valence.as_str(),
                node.script_match,
                node.weight,
                if node.pinned { 1 } else { 0 },
                node.woven_state,
                node.awaiting_condition,
                node.shaped_mechanism,
                node.shaped_breaks_if,
                node.shaped_tax,
                node.anchor_path,
                node.git_hash,
                node.first_observed_at,
                node.last_validated_at,
            ],
        )?;

        self.conn.execute(
            "DELETE FROM memory_fts WHERE node_id = ?1",
            params![node.id],
        )?;
        self.conn.execute(
            "INSERT INTO memory_fts (node_id, title, content, shaped_mechanism, shaped_breaks_if)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                node.id,
                node.title,
                node.content,
                node.shaped_mechanism.as_deref().unwrap_or(""),
                node.shaped_breaks_if.as_deref().unwrap_or(""),
            ],
        )?;
        Ok(())
    }

    pub fn upsert_edge(&self, edge: &MemoryEdge) -> CoreResult<()> {
        self.conn.execute(
            "INSERT INTO memory_edges (id, from_id, to_id, relation, valid_from, valid_until, note, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                 valid_until = excluded.valid_until,
                 note = excluded.note",
            params![
                edge.id,
                edge.from_id,
                edge.to_id,
                edge.relation.as_str(),
                edge.valid_from,
                edge.valid_until,
                edge.note,
                edge.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn count_nodes(&self) -> CoreResult<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(1) FROM memory_nodes", [], |r| r.get(0))?)
    }

    pub fn count_edges(&self) -> CoreResult<i64> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(1) FROM memory_edges", [], |r| r.get(0))?)
    }

    pub fn get_node(&self, id: &str) -> CoreResult<Option<MemoryNode>> {
        self.conn
            .query_row(
                "SELECT id, workspace_id, conversation_id, tier, register, retrieval_state,
                        source_origin, title, content, salience, valence, script_match,
                        weight, pinned, woven_state, awaiting_condition,
                        shaped_mechanism, shaped_breaks_if, shaped_tax,
                        anchor_path, git_hash, first_observed_at, last_validated_at
                 FROM memory_nodes WHERE id = ?1",
                params![id],
                row_to_node,
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn list_nodes(&self) -> CoreResult<Vec<MemoryNode>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, workspace_id, conversation_id, tier, register, retrieval_state,
                    source_origin, title, content, salience, valence, script_match,
                    weight, pinned, woven_state, awaiting_condition,
                    shaped_mechanism, shaped_breaks_if, shaped_tax,
                    anchor_path, git_hash, first_observed_at, last_validated_at
             FROM memory_nodes",
        )?;
        let rows = stmt.query_map([], row_to_node)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn count_incoming_edges(&self, to_id: &str, relation: &str) -> CoreResult<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(DISTINCT from_id) FROM memory_edges WHERE to_id = ?1 AND relation = ?2 AND valid_until IS NULL",
            params![to_id, relation],
            |r| r.get(0),
        )?)
    }

    pub fn count_active_edges(&self, relation: &str) -> CoreResult<i64> {
        Ok(self.conn.query_row(
            "SELECT COUNT(1) FROM memory_edges WHERE relation = ?1 AND valid_until IS NULL",
            params![relation],
            |r| r.get(0),
        )?)
    }

    /// Explicit-only query over dissolved/silent nodes for transient cue recovery.
    pub fn search_silent_fts(&self, query: &str, limit: usize) -> CoreResult<Vec<(MemoryHit, Option<String>)>> {
        let fts_query = sanitize_fts_query(query);
        if fts_query.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn.prepare(
            "SELECT n.id, n.title, n.content, n.tier, n.register, n.retrieval_state,
                    n.weight, n.pinned, n.anchor_path, (-bm25(memory_fts)) AS raw_bm25, n.git_hash
             FROM memory_fts
             JOIN memory_nodes n ON n.id = memory_fts.node_id
             WHERE memory_fts MATCH ?1 AND n.retrieval_state = 'silent'
             ORDER BY raw_bm25 DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts_query, limit as i64], |r| {
            let hit = MemoryHit {
                id: r.get(0)?,
                title: r.get(1)?,
                content: r.get(2)?,
                tier: r.get(3)?,
                register: r.get(4)?,
                retrieval_state: r.get(5)?,
                weight: r.get(6)?,
                pinned: r.get::<_, i64>(7)? != 0,
                anchor_path: r.get(8)?,
                score: r.get::<_, f64>(9)?.max(0.0),
            };
            let git_hash: Option<String> = r.get(10)?;
            Ok((hit, git_hash))
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    pub fn get_title_and_state(&self, id: &str) -> CoreResult<Option<(String, String)>> {
        Ok(self
            .conn
            .query_row(
                "SELECT title, retrieval_state FROM memory_nodes WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?)
    }

    /// Hybrid lexical search over non-silent memory nodes.
    /// Silent (`dissolved.md`) nodes are NEVER returned here; use `cue_recover`.
    pub fn search_fts(&self, query: &str, limit: usize) -> CoreResult<Vec<MemoryHit>> {
        let fts_query = sanitize_fts_query(query);
        if fts_query.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }

        let mut stmt = self.conn.prepare(
            "SELECT n.id, n.title, n.content, n.tier, n.register, n.retrieval_state,
                    n.weight, n.pinned, n.anchor_path,
                    (-bm25(memory_fts)) AS raw_bm25
             FROM memory_fts
             JOIN memory_nodes n ON n.id = memory_fts.node_id
             WHERE memory_fts MATCH ?1 AND n.retrieval_state != 'silent'",
        )?;

        let mut hits: Vec<MemoryHit> = stmt
            .query_map(params![fts_query], |r| {
                let state: String = r.get(5)?;
                let weight: f64 = r.get(6)?;
                let raw_bm25: f64 = r.get(9)?;
                let state_gain = state_gain_str(&state);
                let score = raw_bm25.max(0.0) * state_gain * (1.0 + weight.max(0.0).ln_1p());
                Ok(MemoryHit {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    content: r.get(2)?,
                    tier: r.get(3)?,
                    register: r.get(4)?,
                    retrieval_state: state,
                    weight,
                    pinned: r.get::<_, i64>(7)? != 0,
                    anchor_path: r.get(8)?,
                    score,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits.truncate(limit);
        Ok(hits)
    }
}
