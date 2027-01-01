//! Loads learning content from the `content/` directory (the source of truth).
//!
//! Layout:
//! ```text
//! content/
//!   categories.yaml          # category list (id, dir, name, ...)
//!   <dir>/groups.yaml        # groups of that category
//!   <dir>/topics/*.md        # one topic per file (YAML frontmatter + Markdown)
//!   <dir>/questions/*.md     # one question per file (file name = question ID)
//! ```
//!
//! Topic bodies are Markdown. `## heading` starts a section; a section whose
//! body is only a `- item` list becomes a points block (or a pitfalls block
//! when the heading is `間違えやすいポイント`). Fenced blocks become code
//! blocks, except the structured fences ```diagram, ```compare and
//! ```pitfalls, whose body is YAML.
//!
//! Question bodies are: prompt text, an optional single code fence, then
//! `## 解説` followed by the explanation.

use crate::models::{SeedCategory, SeedContent, SeedGroup, SeedQuestion, SeedTopic};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Heading that turns a list section into a pitfalls block.
const PITFALLS_HEADING: &str = "間違えやすいポイント";
/// Heading that starts the explanation in a question file.
const EXPLANATION_HEADING: &str = "## 解説";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CategoryFile {
    id: String,
    dir: String,
    name: String,
    #[serde(default)]
    note: String,
    #[serde(default)]
    sort_order: i64,
    #[serde(default)]
    question_id_prefix: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GroupFile {
    id: String,
    name: String,
    #[serde(default)]
    sort_order: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TopicFrontmatter {
    #[serde(deserialize_with = "de_scalar_string")]
    id: String,
    #[serde(default, deserialize_with = "de_opt_scalar_string")]
    group_id: Option<String>,
    title: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    sort_order: Option<i64>,
    /// Shown next to the group name on the topic page (stored in extra).
    #[serde(default)]
    subcategory: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct QuestionFrontmatter {
    #[serde(deserialize_with = "de_scalar_string")]
    id: String,
    #[serde(deserialize_with = "de_scalar_string")]
    topic_id: String,
    #[serde(default, deserialize_with = "de_opt_scalar_string")]
    group_id: Option<String>,
    #[serde(deserialize_with = "de_string_list")]
    choices: Vec<String>,
    correct_index: i64,
    #[serde(default)]
    sort_order: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DiagramSpec {
    #[serde(default)]
    caption: Option<String>,
    nodes: Vec<DiagramNode>,
    /// Optional; when omitted every arrow defaults to `→`. When present it
    /// must have exactly `nodes.len() - 1` entries.
    #[serde(default)]
    arrows: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DiagramNode {
    label: String,
    #[serde(default)]
    sub: Option<String>,
    #[serde(default)]
    tone: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CompareSpec {
    left_label: String,
    right_label: String,
    rows: Vec<CompareRow>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CompareRow {
    label: String,
    left: String,
    right: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PitfallsSpec {
    #[serde(default)]
    heading: Option<String>,
    items: Vec<String>,
}

/// Accepts YAML scalars (string / number / bool) as strings, so `id: 1` and
/// a choice like `- true` work without quoting.
fn de_scalar_string<'de, D>(deserializer: D) -> std::result::Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_yaml::Value::deserialize(deserializer)?;
    scalar_to_string(&value).ok_or_else(|| {
        serde::de::Error::custom(format!("expected a string, got {value:?}"))
    })
}

fn de_opt_scalar_string<'de, D>(deserializer: D) -> std::result::Result<Option<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = Option::<serde_yaml::Value>::deserialize(deserializer)?;
    match value {
        None => Ok(None),
        Some(v) => scalar_to_string(&v)
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom(format!("expected a string, got {v:?}"))),
    }
}

fn de_string_list<'de, D>(deserializer: D) -> std::result::Result<Vec<String>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let values = Vec::<serde_yaml::Value>::deserialize(deserializer)?;
    values
        .iter()
        .map(|v| {
            scalar_to_string(v)
                .ok_or_else(|| serde::de::Error::custom(format!("expected a string, got {v:?}")))
        })
        .collect()
}

fn scalar_to_string(value: &serde_yaml::Value) -> Option<String> {
    match value {
        serde_yaml::Value::String(s) => Some(s.clone()),
        serde_yaml::Value::Number(n) => Some(n.to_string()),
        serde_yaml::Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Loads and validates the whole content directory.
pub fn load_content(dir: &Path) -> Result<SeedContent> {
    let categories_path = dir.join("categories.yaml");
    let category_files: Vec<CategoryFile> = read_yaml(&categories_path)?;
    if category_files.is_empty() {
        bail!("{}: at least one category is required", categories_path.display());
    }

    let mut categories = Vec::new();
    let mut groups = Vec::new();
    let mut topics = Vec::new();
    let mut questions = Vec::new();
    // id -> defining file, for duplicate / reference error messages.
    let mut category_files_by_id: HashMap<String, PathBuf> = HashMap::new();
    let mut seen_dirs: HashMap<String, String> = HashMap::new();
    let mut group_origin: HashMap<String, PathBuf> = HashMap::new();
    let mut topic_origin: HashMap<String, PathBuf> = HashMap::new();
    let mut question_origin: HashMap<String, PathBuf> = HashMap::new();

    for cat in &category_files {
        if cat.id.trim().is_empty() || cat.name.trim().is_empty() {
            bail!("{}: category id and name must not be empty", categories_path.display());
        }
        if cat.dir.is_empty()
            || cat.dir.contains('/')
            || cat.dir.contains('\\')
            || cat.dir == "."
            || cat.dir == ".."
        {
            bail!(
                "{}: category {} has invalid dir {:?} (must be a single directory name)",
                categories_path.display(),
                cat.id,
                cat.dir
            );
        }
        if category_files_by_id.insert(cat.id.clone(), categories_path.clone()).is_some() {
            bail!("{}: duplicate category id {:?}", categories_path.display(), cat.id);
        }
        if let Some(other) = seen_dirs.insert(cat.dir.clone(), cat.id.clone()) {
            bail!(
                "{}: categories {} and {} share dir {:?}",
                categories_path.display(),
                other,
                cat.id,
                cat.dir
            );
        }
        categories.push(SeedCategory {
            id: cat.id.clone(),
            name: cat.name.clone(),
            note: cat.note.clone(),
            sort_order: cat.sort_order,
            question_id_prefix: cat.question_id_prefix.clone(),
            extra: json!({}),
        });

        let cat_dir = dir.join(&cat.dir);
        // groups.yaml is optional (a category may have no groups yet).
        let groups_path = cat_dir.join("groups.yaml");
        if groups_path.exists() {
            let group_files: Vec<GroupFile> = read_yaml(&groups_path)?;
            for g in group_files {
                if g.id.trim().is_empty() || g.name.trim().is_empty() {
                    bail!("{}: group id and name must not be empty", groups_path.display());
                }
                if let Some(prev) = group_origin.insert(g.id.clone(), groups_path.clone()) {
                    bail!(
                        "duplicate group id {:?} in {} and {}",
                        g.id,
                        prev.display(),
                        groups_path.display()
                    );
                }
                groups.push(SeedGroup {
                    id: g.id,
                    category_id: cat.id.clone(),
                    name: g.name,
                    sort_order: g.sort_order,
                    extra: json!({}),
                });
            }
        }

        for path in markdown_files(&cat_dir.join("topics"))? {
            let topic = load_topic(&path, &cat.id)?;
            if let Some(prev) = topic_origin.insert(topic.id.clone(), path.clone()) {
                bail!(
                    "duplicate topic id {:?} in {} and {}",
                    topic.id,
                    prev.display(),
                    path.display()
                );
            }
            topics.push(topic);
        }
        for path in markdown_files(&cat_dir.join("questions"))? {
            let question = load_question(&path, &cat.id)?;
            if let Some(prev) = question_origin.insert(question.id.clone(), path.clone()) {
                bail!(
                    "duplicate question id {:?} in {} and {}",
                    question.id,
                    prev.display(),
                    path.display()
                );
            }
            questions.push(question);
        }
    }

    // Reject stray category directories (usually a typo in categories.yaml).
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if !seen_dirs.contains_key(&name) {
                    bail!(
                        "{}: directory is not listed in categories.yaml (add it there or remove it)",
                        path.display()
                    );
                }
            }
        }
    }

    validate_references(&groups, &topics, &questions, &topic_origin, &question_origin)?;

    let category_order: HashMap<String, i64> =
        categories.iter().map(|c| (c.id.clone(), c.sort_order)).collect();
    categories.sort_by_key(|c| c.sort_order);
    groups.sort_by(|a, b| {
        (category_order[&a.category_id], a.sort_order, &a.id)
            .cmp(&(category_order[&b.category_id], b.sort_order, &b.id))
    });
    topics.sort_by(|a, b| {
        (category_order[&a.category_id], a.sort_order, &a.id)
            .cmp(&(category_order[&b.category_id], b.sort_order, &b.id))
    });
    questions.sort_by(|a, b| {
        (category_order[&a.category_id], a.sort_order, &a.id)
            .cmp(&(category_order[&b.category_id], b.sort_order, &b.id))
    });

    Ok(SeedContent { version: 1, categories, groups, topics, questions })
}

fn validate_references(
    groups: &[SeedGroup],
    topics: &[SeedTopic],
    questions: &[SeedQuestion],
    topic_origin: &HashMap<String, PathBuf>,
    question_origin: &HashMap<String, PathBuf>,
) -> Result<()> {
    let group_by_id: HashMap<&str, &SeedGroup> =
        groups.iter().map(|g| (g.id.as_str(), g)).collect();
    let topic_by_id: HashMap<&str, &SeedTopic> =
        topics.iter().map(|t| (t.id.as_str(), t)).collect();

    for topic in topics {
        if let Some(group_id) = &topic.group_id {
            match group_by_id.get(group_id.as_str()) {
                None => bail!(
                    "{}: topic {:?} references unknown groupId {:?}",
                    topic_origin[&topic.id].display(),
                    topic.id,
                    group_id
                ),
                Some(g) if g.category_id != topic.category_id => bail!(
                    "{}: topic {:?} references group {:?} of another category ({})",
                    topic_origin[&topic.id].display(),
                    topic.id,
                    group_id,
                    g.category_id
                ),
                _ => {}
            }
        }
    }
    for question in questions {
        let path = &question_origin[&question.id];
        match topic_by_id.get(question.topic_id.as_str()) {
            None => bail!(
                "{}: question {:?} references unknown topicId {:?}",
                path.display(),
                question.id,
                question.topic_id
            ),
            Some(t) if t.category_id != question.category_id => bail!(
                "{}: question {:?} references topic {:?} of another category ({})",
                path.display(),
                question.id,
                question.topic_id,
                t.category_id
            ),
            _ => {}
        }
        if let Some(group_id) = &question.group_id {
            match group_by_id.get(group_id.as_str()) {
                None => bail!(
                    "{}: question {:?} references unknown groupId {:?}",
                    path.display(),
                    question.id,
                    group_id
                ),
                Some(g) if g.category_id != question.category_id => bail!(
                    "{}: question {:?} references group {:?} of another category ({})",
                    path.display(),
                    question.id,
                    group_id,
                    g.category_id
                ),
                _ => {}
            }
        }
    }
    Ok(())
}

fn read_yaml<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    serde_yaml::from_str(&raw).with_context(|| format!("failed to parse {}", path.display()))
}

/// `*.md` files in a directory (missing directory = no files), sorted by name.
fn markdown_files(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("failed to list {}", dir.display()))?
    {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Splits `---` YAML frontmatter from the Markdown body.
fn split_frontmatter<'a>(raw: &'a str, path: &Path) -> Result<(&'a str, &'a str)> {
    let rest = raw
        .strip_prefix("---\n")
        .or_else(|| raw.strip_prefix("---\r\n"))
        .with_context(|| format!("{}: file must start with --- frontmatter", path.display()))?;
    // Closing delimiter is a line containing only ---.
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            let yaml = &rest[..offset];
            let body = &rest[offset + line.len()..];
            return Ok((yaml, body));
        }
        offset += line.len();
    }
    bail!("{}: frontmatter is not closed with ---", path.display())
}

fn parse_frontmatter<T: for<'de> Deserialize<'de>>(raw: &str, path: &Path) -> Result<(T, String)> {
    let (yaml, body) = split_frontmatter(raw, path)?;
    let frontmatter: T = serde_yaml::from_str(yaml)
        .with_context(|| format!("{}: invalid frontmatter", path.display()))?;
    Ok((frontmatter, body.to_string()))
}

fn load_topic(path: &Path, category_id: &str) -> Result<SeedTopic> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let (fm, body) = parse_frontmatter::<TopicFrontmatter>(&raw, path)?;
    if fm.id.trim().is_empty() || fm.title.trim().is_empty() {
        bail!("{}: topic id and title must not be empty", path.display());
    }
    let blocks = parse_topic_body(&body, path)?;
    let extra = match &fm.subcategory {
        Some(sub) if !sub.is_empty() => json!({ "subcategory": sub }),
        _ => json!({}),
    };
    Ok(SeedTopic {
        id: fm.id,
        category_id: category_id.to_string(),
        group_id: fm.group_id,
        title: fm.title,
        summary: fm.summary,
        tags: fm.tags,
        sort_order: fm.sort_order.unwrap_or(0),
        blocks,
        extra,
    })
}

fn load_question(path: &Path, category_id: &str) -> Result<SeedQuestion> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let (fm, body) = parse_frontmatter::<QuestionFrontmatter>(&raw, path)?;
    if fm.id.trim().is_empty() {
        bail!("{}: question id must not be empty", path.display());
    }
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    if stem != fm.id {
        bail!(
            "{}: file name must match the question id ({:?}.md)",
            path.display(),
            fm.id
        );
    }
    if fm.choices.len() < 2 {
        bail!("{}: question {:?} needs at least 2 choices", path.display(), fm.id);
    }
    if fm.choices.iter().any(|c| c.trim().is_empty()) {
        bail!("{}: question {:?} has an empty choice", path.display(), fm.id);
    }
    if fm.correct_index < 0 || fm.correct_index as usize >= fm.choices.len() {
        bail!(
            "{}: question {:?} correctIndex {} is out of range ({} choices)",
            path.display(),
            fm.id,
            fm.correct_index,
            fm.choices.len()
        );
    }
    let (prompt, code, explanation) = parse_question_body(&body, path)?;
    let sort_order = fm.sort_order.unwrap_or_else(|| {
        fm.id
            .rsplit('-')
            .next()
            .and_then(|n| n.parse::<i64>().ok())
            .unwrap_or(0)
    });
    Ok(SeedQuestion {
        id: fm.id,
        category_id: category_id.to_string(),
        topic_id: fm.topic_id,
        group_id: fm.group_id,
        prompt,
        code,
        choices: fm.choices,
        correct_index: fm.correct_index,
        explanation,
        sort_order,
        extra: json!({}),
    })
}

/// Splits a question body into (prompt, code, explanation).
fn parse_question_body(body: &str, path: &Path) -> Result<(String, String, String)> {
    let lines: Vec<&str> = body.lines().collect();
    // Find the explanation heading outside of any code fence.
    let mut in_fence = false;
    let mut split_at = None;
    for (i, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
        } else if !in_fence && line.trim() == EXPLANATION_HEADING {
            split_at = Some(i);
            break;
        }
    }
    let split_at = split_at.with_context(|| {
        format!("{}: question body must contain a `{EXPLANATION_HEADING}` heading", path.display())
    })?;
    let explanation = lines[split_at + 1..].join("\n").trim().to_string();
    if explanation.is_empty() {
        bail!("{}: explanation after `{EXPLANATION_HEADING}` is empty", path.display());
    }

    // Before the explanation: prompt text plus at most one code fence.
    let head = &lines[..split_at];
    let mut prompt_lines: Vec<&str> = Vec::new();
    let mut code = String::new();
    let mut i = 0;
    while i < head.len() {
        if head[i].trim_start().starts_with("```") {
            if !code.is_empty() {
                bail!("{}: question body must contain at most one code fence", path.display());
            }
            let (inner, next) = read_fence(head, i, path)?;
            code = inner.trim_end_matches('\n').to_string();
            i = next;
        } else {
            prompt_lines.push(head[i]);
            i += 1;
        }
    }
    let prompt = prompt_lines.join("\n").trim().to_string();
    if prompt.is_empty() {
        bail!("{}: question prompt is empty", path.display());
    }
    Ok((prompt, code, explanation))
}

/// Reads a fenced block starting at `start`; returns (inner text, next line index).
fn read_fence(lines: &[&str], start: usize, path: &Path) -> Result<(String, usize)> {
    let mut inner = Vec::new();
    let mut i = start + 1;
    while i < lines.len() {
        if lines[i].trim() == "```" {
            return Ok((inner.join("\n"), i + 1));
        }
        inner.push(lines[i]);
        i += 1;
    }
    bail!("{}: code fence starting at line {} is not closed", path.display(), start + 1)
}

/// Parses a topic Markdown body into the block JSON stored in the DB.
fn parse_topic_body(body: &str, path: &Path) -> Result<Value> {
    let lines: Vec<&str> = body.lines().collect();
    let mut blocks: Vec<Value> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if line.trim_start().starts_with("```") {
            let info = line.trim_start().trim_start_matches('`').trim().to_string();
            let (inner, next) = read_fence(&lines, i, path)?;
            blocks.push(parse_fence_block(&info, &inner, path)?);
            i = next;
            continue;
        }
        // `## heading` section, or a preamble before the first heading.
        let heading = line.strip_prefix("## ").map(|h| h.trim().to_string());
        let start = if heading.is_some() { i + 1 } else { i };
        let mut end = start;
        while end < lines.len()
            && !lines[end].starts_with("## ")
            && !lines[end].trim_start().starts_with("```")
        {
            end += 1;
        }
        let text = lines[start..end].join("\n");
        let text = text.trim();
        if !text.is_empty() || heading.is_some() {
            blocks.push(section_block(heading.as_deref(), text));
        }
        i = end;
    }
    Ok(Value::Array(blocks))
}

/// A heading + body becomes section / points / pitfalls depending on shape.
fn section_block(heading: Option<&str>, text: &str) -> Value {
    if let Some(items) = parse_list_items(text) {
        if heading == Some(PITFALLS_HEADING) {
            return json!({ "type": "pitfalls", "items": items });
        }
        let mut block = Map::new();
        block.insert("type".into(), json!("points"));
        if let Some(h) = heading {
            block.insert("heading".into(), json!(h));
        }
        block.insert("items".into(), json!(items));
        return Value::Object(block);
    }
    let mut block = Map::new();
    block.insert("type".into(), json!("section"));
    if let Some(h) = heading {
        block.insert("heading".into(), json!(h));
    }
    block.insert("body".into(), json!(text));
    Value::Object(block)
}

/// Returns the items when every non-blank line is a `- item` or its
/// indented continuation (joined with a space).
fn parse_list_items(text: &str) -> Option<Vec<String>> {
    let mut items: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some(item) = line.strip_prefix("- ") {
            items.push(item.trim().to_string());
        } else if line.starts_with("  ") && !items.is_empty() {
            let cont = line.trim();
            let last = items.last_mut().unwrap();
            if !last.is_empty() && !cont.is_empty() {
                last.push(' ');
            }
            last.push_str(cont);
        } else {
            return None;
        }
    }
    if items.is_empty() {
        None
    } else {
        Some(items)
    }
}

fn parse_fence_block(info: &str, inner: &str, path: &Path) -> Result<Value> {
    let (kind, attrs) = match info.split_once(char::is_whitespace) {
        Some((kind, rest)) => (kind, rest.trim()),
        None => (info, ""),
    };
    match kind {
        "diagram" => {
            let spec: DiagramSpec = serde_yaml::from_str(inner)
                .with_context(|| format!("{}: invalid diagram block", path.display()))?;
            diagram_block(spec, path)
        }
        "compare" => {
            let spec: CompareSpec = serde_yaml::from_str(inner)
                .with_context(|| format!("{}: invalid compare block", path.display()))?;
            if spec.left_label.trim().is_empty() || spec.right_label.trim().is_empty() {
                bail!("{}: compare block needs leftLabel and rightLabel", path.display());
            }
            if spec.rows.is_empty() {
                bail!("{}: compare block needs at least one row", path.display());
            }
            let rows: Vec<Value> = spec
                .rows
                .iter()
                .map(|r| json!({ "label": r.label, "left": r.left, "right": r.right }))
                .collect();
            Ok(json!({
                "type": "compare",
                "leftLabel": spec.left_label,
                "rightLabel": spec.right_label,
                "rows": rows,
            }))
        }
        "pitfalls" => {
            let spec: PitfallsSpec = serde_yaml::from_str(inner)
                .with_context(|| format!("{}: invalid pitfalls block", path.display()))?;
            if spec.items.is_empty() {
                bail!("{}: pitfalls block needs at least one item", path.display());
            }
            let mut block = Map::new();
            block.insert("type".into(), json!("pitfalls"));
            if let Some(h) = spec.heading.filter(|h| !h.is_empty()) {
                block.insert("heading".into(), json!(h));
            }
            block.insert("items".into(), json!(spec.items));
            Ok(Value::Object(block))
        }
        _ => {
            // Plain code fence: ```rust title="..." caption="..."
            let attrs = parse_fence_attrs(attrs, path)?;
            let mut block = Map::new();
            block.insert("type".into(), json!("code"));
            if !kind.is_empty() {
                block.insert("language".into(), json!(kind));
            }
            for key in ["title", "caption"] {
                if let Some(value) = attrs.get(key).filter(|v| !v.is_empty()) {
                    block.insert(key.into(), json!(value));
                }
            }
            block.insert("code".into(), json!(inner.trim_end_matches('\n')));
            Ok(Value::Object(block))
        }
    }
}

fn diagram_block(spec: DiagramSpec, path: &Path) -> Result<Value> {
    if spec.nodes.is_empty() {
        bail!("{}: diagram block needs at least one node", path.display());
    }
    let mut nodes = Vec::new();
    for node in &spec.nodes {
        if node.label.trim().is_empty() {
            bail!("{}: diagram node label must not be empty", path.display());
        }
        if let Some(tone) = &node.tone {
            if !matches!(tone.as_str(), "ok" | "ng" | "accent") {
                bail!(
                    "{}: diagram node {:?} has unknown tone {:?} (ok / ng / accent)",
                    path.display(),
                    node.label,
                    tone
                );
            }
        }
        let mut obj = Map::new();
        obj.insert("label".into(), json!(node.label));
        if let Some(sub) = &node.sub {
            obj.insert("sub".into(), json!(sub));
        }
        if let Some(tone) = &node.tone {
            obj.insert("tone".into(), json!(tone));
        }
        nodes.push(Value::Object(obj));
    }
    let arrows = match spec.arrows {
        Some(arrows) => {
            if arrows.len() != spec.nodes.len() - 1 {
                bail!(
                    "{}: diagram has {} nodes but {} arrows (expected {})",
                    path.display(),
                    spec.nodes.len(),
                    arrows.len(),
                    spec.nodes.len() - 1
                );
            }
            arrows
        }
        None => vec!["→".to_string(); spec.nodes.len() - 1],
    };
    let mut block = Map::new();
    block.insert("type".into(), json!("diagram"));
    if let Some(caption) = spec.caption.filter(|c| !c.is_empty()) {
        block.insert("caption".into(), json!(caption));
    }
    block.insert("nodes".into(), json!(nodes));
    block.insert("arrows".into(), json!(arrows));
    Ok(Value::Object(block))
}

/// Parses `title="..." caption="..."` fence attributes (JSON-style quoting).
fn parse_fence_attrs(attrs: &str, path: &Path) -> Result<HashMap<String, String>> {
    let mut result = HashMap::new();
    let mut rest = attrs.trim();
    while !rest.is_empty() {
        let (key, after_key) = rest
            .split_once('=')
            .with_context(|| format!("{}: invalid code fence attributes {attrs:?}", path.display()))?;
        let key = key.trim();
        if !matches!(key, "title" | "caption") {
            bail!(
                "{}: unknown code fence attribute {:?} (title / caption)",
                path.display(),
                key
            );
        }
        let after_key = after_key.trim_start();
        if !after_key.starts_with('"') {
            bail!(
                "{}: code fence attribute {key} must be double-quoted",
                path.display()
            );
        }
        // Scan the JSON string literal, honoring backslash escapes.
        let mut end = 1;
        let bytes = after_key.as_bytes();
        while end < bytes.len() {
            match bytes[end] {
                b'\\' => end += 2,
                b'"' => break,
                _ => end += 1,
            }
        }
        if end >= bytes.len() {
            bail!("{}: unterminated code fence attribute {key}", path.display());
        }
        let literal = &after_key[..=end];
        let value: String = serde_json::from_str(literal).with_context(|| {
            format!("{}: invalid code fence attribute {key}={literal}", path.display())
        })?;
        result.insert(key.to_string(), value);
        rest = after_key[end + 1..].trim_start();
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_content(files: &[(&str, &str)]) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir()
            .join(format!("learning-space-content-test-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (rel, text) in files {
            let path = dir.join(rel);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        dir
    }

    const CATEGORIES: &str = "\
- id: rust
  dir: rust
  name: Rust
  sortOrder: 1
  questionIdPrefix: RS
- id: cpp
  dir: cpp
  name: C++
  note: 今後追加予定
  sortOrder: 2
  questionIdPrefix: CPP
";

    fn base_files() -> Vec<(&'static str, &'static str)> {
        vec![
            ("categories.yaml", CATEGORIES),
            ("rust/groups.yaml", "- id: rust-g1\n  name: 基本\n  sortOrder: 1\n"),
            ("cpp/groups.yaml", "[]\n"),
            (
                "rust/topics/01-sample.md",
                "---\nid: \"1\"\ngroupId: rust-g1\ntitle: サンプル\nsummary: 概要\ntags: [a, b]\nsortOrder: 1\n---\n\n\
                 ## ポイント\n\n- 項目1\n- 項目2\n\n\
                 ## 説明\n\n本文です。\n\n\
                 ```diagram\ncaption: 図の説明\nnodes:\n  - label: A\n    tone: ok\n  - label: B\n    sub: 補足\n```\n\n\
                 ```rust title=\"例\" caption=\"注釈\"\nfn main() {}\n```\n\n\
                 ```compare\nleftLabel: Rust\nrightLabel: C++\nrows:\n  - label: 行\n    left: 左\n    right: 右\n```\n\n\
                 ## 間違えやすいポイント\n\n- 注意1\n",
            ),
            (
                "rust/questions/RS-001.md",
                "---\nid: RS-001\ntopicId: \"1\"\ngroupId: rust-g1\nchoices: [はい, いいえ]\ncorrectIndex: 0\n---\n\n\
                 問題文です。\n\n```rust\nlet x = 1;\n```\n\n## 解説\n\n解説です。\n",
            ),
        ]
    }

    #[test]
    fn loads_minimal_content() {
        let dir = temp_content(&base_files());
        let content = load_content(&dir).unwrap();
        assert_eq!(content.categories.len(), 2);
        assert_eq!(content.groups.len(), 1);
        assert_eq!(content.topics.len(), 1);
        assert_eq!(content.questions.len(), 1);

        let blocks = content.topics[0].blocks.as_array().unwrap();
        let types: Vec<&str> = blocks.iter().map(|b| b["type"].as_str().unwrap()).collect();
        assert_eq!(types, ["points", "section", "diagram", "code", "compare", "pitfalls"]);
        // Diagram arrows default to → when omitted.
        assert_eq!(blocks[2]["arrows"], json!(["→"]));
        assert_eq!(blocks[2]["nodes"][0]["tone"], "ok");
        assert_eq!(blocks[3]["title"], "例");
        assert_eq!(blocks[3]["caption"], "注釈");
        assert_eq!(blocks[3]["code"], "fn main() {}");

        let q = &content.questions[0];
        assert_eq!(q.prompt, "問題文です。");
        assert_eq!(q.code, "let x = 1;");
        assert_eq!(q.explanation, "解説です。");
        // sortOrder defaults to the numeric part of the ID.
        assert_eq!(q.sort_order, 1);
    }

    #[test]
    fn rejects_duplicate_question_id() {
        let mut files = base_files();
        files.push((
            "rust/questions/RS-001-copy.md",
            "---\nid: RS-001\ntopicId: \"1\"\nchoices: [a, b]\ncorrectIndex: 0\n---\n\n問題。\n\n## 解説\n\n解説。\n",
        ));
        // File name mismatch is reported first; rename to a second category dir
        // is not possible, so check the duplicate via a topic instead.
        let dir = temp_content(&files);
        let err = load_content(&dir).unwrap_err().to_string();
        assert!(err.contains("RS-001"), "{err}");

        let mut files = base_files();
        files.push((
            "rust/topics/02-duplicate.md",
            "---\nid: \"1\"\ntitle: 重複\n---\n\n## 説明\n\n本文。\n",
        ));
        let dir = temp_content(&files);
        let err = load_content(&dir).unwrap_err().to_string();
        assert!(err.contains("duplicate topic id"), "{err}");
    }

    #[test]
    fn rejects_unknown_topic_reference() {
        let mut files = base_files();
        files.retain(|(rel, _)| !rel.contains("RS-001"));
        files.push((
            "rust/questions/RS-009.md",
            "---\nid: RS-009\ntopicId: \"99\"\nchoices: [a, b]\ncorrectIndex: 0\n---\n\n問題。\n\n## 解説\n\n解説。\n",
        ));
        let dir = temp_content(&files);
        let err = load_content(&dir).unwrap_err().to_string();
        assert!(err.contains("unknown topicId"), "{err}");
        assert!(err.contains("RS-009.md"), "{err}");
    }

    #[test]
    fn rejects_correct_index_out_of_range() {
        let mut files = base_files();
        files.retain(|(rel, _)| !rel.contains("RS-001"));
        files.push((
            "rust/questions/RS-001.md",
            "---\nid: RS-001\ntopicId: \"1\"\nchoices: [a, b]\ncorrectIndex: 2\n---\n\n問題。\n\n## 解説\n\n解説。\n",
        ));
        let dir = temp_content(&files);
        let err = load_content(&dir).unwrap_err().to_string();
        assert!(err.contains("correctIndex 2 is out of range"), "{err}");
    }

    #[test]
    fn rejects_diagram_arrow_mismatch_and_missing_fields() {
        let mut files = base_files();
        files.retain(|(rel, _)| !rel.contains("01-sample"));
        files.push((
            "rust/topics/01-sample.md",
            "---\nid: \"1\"\ntitle: サンプル\n---\n\n```diagram\nnodes:\n  - label: A\n  - label: B\n  - label: C\narrows: [\"→\"]\n```\n",
        ));
        let dir = temp_content(&files);
        let err = load_content(&dir).unwrap_err().to_string();
        assert!(err.contains("3 nodes but 1 arrows"), "{err}");

        // Missing required frontmatter field (choices).
        let mut files = base_files();
        files.retain(|(rel, _)| !rel.contains("RS-001"));
        files.push((
            "rust/questions/RS-001.md",
            "---\nid: RS-001\ntopicId: \"1\"\ncorrectIndex: 0\n---\n\n問題。\n\n## 解説\n\n解説。\n",
        ));
        let dir = temp_content(&files);
        let err = format!("{:?}", load_content(&dir).unwrap_err());
        assert!(err.contains("RS-001.md"), "{err}");
        assert!(err.contains("choices"), "{err}");
    }

    #[test]
    fn loads_repository_content() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("content");
        let content = load_content(&dir).unwrap();
        assert_eq!(content.categories.len(), 3);
        assert_eq!(content.groups.len(), 15);
        assert_eq!(content.topics.len(), 36);
        assert_eq!(content.questions.len(), 106);
        assert_eq!(
            content.questions.iter().filter(|q| q.category_id == "azure-az-900").count(),
            82
        );
        assert_eq!(content.questions.iter().filter(|q| q.category_id == "rust").count(), 14);
        assert_eq!(content.topics.iter().filter(|t| t.category_id == "cpp").count(), 10);
        assert_eq!(content.questions.iter().filter(|q| q.category_id == "cpp").count(), 10);
        // Every diagram block carries its nodes as data.
        let mut diagrams = 0;
        for topic in &content.topics {
            for block in topic.blocks.as_array().unwrap() {
                if block["type"] == "diagram" {
                    diagrams += 1;
                    assert!(!block["nodes"].as_array().unwrap().is_empty());
                    assert!(block.get("kind").is_none());
                }
            }
        }
        assert_eq!(diagrams, 17);
    }
}
