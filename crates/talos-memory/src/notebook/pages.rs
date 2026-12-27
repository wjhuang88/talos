use super::*;

fn directory(
    db: &Connection,
    book: &str,
    query: Option<&str>,
    cursor: Option<&str>,
    limit: Option<usize>,
) -> Result<NotebookResult> {
    let limit = limit.unwrap_or(MAX_RESULTS);
    let owner: String = db.query_row("SELECT profile FROM consent WHERE singleton=1", [], |r| {
        r.get(0)
    })?;
    let key = |id: &str| format!("{id}.{}", digest(&[&owner, book, query.unwrap_or(""), id]));
    let after = match cursor {
        None => "",
        Some(value) => {
            let (id, _) = value.split_once('.').ok_or(Error::Invalid)?;
            if Uuid::parse_str(id).is_err() || key(id) != value {
                return Err(Error::Invalid);
            }
            id
        }
    };
    let mut stmt = db.prepare(
        "SELECT id,title,revision,
        CASE WHEN ?3 IS NOT NULL THEN substr(body,max(1,instr(lower(body),lower(?3))-40),144) END
        FROM pages WHERE book=?1 AND id>?2 AND
        (?3 IS NULL OR instr(lower(title),lower(?3))>0 OR instr(lower(body),lower(?3))>0)
        ORDER BY id LIMIT ?4",
    )?;
    let rows = stmt.query_map(params![book, after, query, (limit + 1) as i64], |row| {
        let id: String = row.get(0)?;
        let title: String = row.get(1)?;
        let revision: i64 = row.get(2)?;
        Ok(PageSummary {
            id,
            title,
            revision,
            excerpt: row.get(3)?,
        })
    })?;
    let mut entries = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let next = if entries.len() > limit {
        entries.pop();
        entries.last().map(|x| key(&x.id))
    } else {
        None
    };
    Ok(NotebookResult::Directory {
        pages: entries,
        next_cursor: next,
    })
}

pub(super) fn apply(
    db: &Connection,
    book: &str,
    action: &Action,
    model: bool,
) -> Result<NotebookResult> {
    match action {
        Action::List { limit, cursor, .. } => directory(db, book, None, cursor.as_deref(), *limit),
        Action::Search {
            limit,
            cursor,
            query,
            ..
        } => directory(db, book, Some(query), cursor.as_deref(), *limit),
        Action::Read { id, .. } => db
            .query_row(
                "SELECT title,body,revision,created,updated FROM pages WHERE book=?1 AND id=?2",
                params![book, id],
                |r| {
                    let title: String = r.get(0)?;
                    let content: String = r.get(1)?;
                    let revision: i64 = r.get(2)?;
                    let created_at: String = r.get(3)?;
                    let updated_at: String = r.get(4)?;
                    Ok(NotebookResult::Page {
                        id: id.clone(),
                        title,
                        content,
                        revision,
                        created_at,
                        updated_at,
                    })
                },
            )
            .optional()?
            .ok_or(Error::Missing),
        Action::Delete {
            id,
            expected_revision,
            ..
        } => {
            let rev = revision(db, book, id)?;
            if *expected_revision != rev {
                return Err(Error::Conflict);
            }
            let removed = db.execute(
                "DELETE FROM pages WHERE book=?1 AND id=?2 AND revision=?3",
                params![book, id, rev],
            )?;
            if removed != 1 {
                return Err(Error::Conflict);
            }
            Ok(NotebookResult::Deleted {
                deleted: id.clone(),
            })
        }
        Action::Write {
            title,
            content,
            id,
            expected_revision,
            ..
        } => {
            let title = title.as_deref().ok_or(Error::Invalid)?;
            let source = match (model, book.is_empty()) {
                (true, true) => "user-quote",
                (true, false) => "model-task",
                (false, _) => "owner",
            };
            let next = match (id, expected_revision) {
                (Some(id), Some(expected)) if revision(db, book, id)? == *expected => {
                    expected.checked_add(1).ok_or(Error::Conflict)?
                }
                (None, None) => 1,
                _ => return Err(Error::Conflict),
            };
            let id = id.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
            let (count, bytes): (i64, i64) = db.query_row(
                "SELECT count(*),coalesce(sum(length(cast(title AS BLOB))+
                 length(cast(body AS BLOB))),0) FROM pages WHERE book=?1 AND id<>?2",
                params![book, id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if count >= MAX_PAGES as i64
                || bytes + (title.len() + content.len()) as i64 > MAX_BYTES as i64
            {
                return Err(Error::Quota);
            }
            if db
                .prepare("SELECT 1 FROM pages WHERE book=?1 AND title=?2 AND body=?3")?
                .exists(params![book, title, content])?
            {
                return Err(Error::Conflict);
            }
            let now = chrono::Utc::now().to_rfc3339();
            if next == 1 {
                db.execute(
                    "INSERT INTO pages(book,id,title,body,revision,created,updated,source)
                 VALUES(?1,?2,?3,?4,1,?5,?5,?6)",
                    params![book, id, title, content, now, source],
                )?;
            } else {
                let changed = db.execute(
                    "UPDATE pages SET title=?1,body=?2,revision=?3,updated=?4,source=?5
                 WHERE book=?6 AND id=?7 AND revision=?8",
                    params![
                        title,
                        content,
                        next,
                        now,
                        source,
                        book,
                        id,
                        expected_revision
                    ],
                )?;
                if changed != 1 {
                    return Err(Error::Conflict);
                }
            }
            Ok(NotebookResult::Written { id, revision: next })
        }
    }
}

fn revision(db: &Connection, book: &str, id: &str) -> Result<i64> {
    db.query_row(
        "SELECT revision FROM pages WHERE book=?1 AND id=?2",
        params![book, id],
        |r| r.get(0),
    )
    .optional()?
    .ok_or(Error::Missing)
}
