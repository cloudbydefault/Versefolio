use crate::import::osis::{order_index, osis_from_usfm_id, testament_for_osis};
use crate::import::usfm_strip::strip_inline_usfm;
use crate::error::{AppError, AppResult};
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct ParsedHeading {
    pub osis_id: String,
    pub chapter: u32,
    pub before_verse: u32,
    pub level: u8,
    pub display_text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParsedVerse {
    pub osis_id: String,
    pub chapter: u32,
    pub verse: u32,
    pub verse_label: String,
    pub display_text: String,
    /// Verse body before inline stripping (for lexical extraction only).
    pub raw_usfm: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ParsedBook {
    pub usfm_id: String,
    pub osis_id: String,
    pub name_en: String,
    pub name_fr: String,
    pub headings: Vec<ParsedHeading>,
    pub verses: Vec<ParsedVerse>,
}

pub fn parse_usfm_file(path: &Path) -> AppResult<ParsedBook> {
    let content = std::fs::read_to_string(path)?;
    parse_usfm_content(&content, path.display().to_string())
}

pub fn parse_usfm_content(content: &str, source_label: String) -> AppResult<ParsedBook> {
    let mut usfm_id = String::new();
    let mut osis_id = String::new();
    let mut name_en = String::new();
    let mut name_fr = String::new();
    let mut chapter: u32 = 0;
    let mut headings = Vec::new();
    let mut verses: Vec<ParsedVerse> = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.trim_end();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("\\id ") {
            usfm_id = line[4..].split_whitespace().next().unwrap_or("").to_string();
            osis_id = osis_from_usfm_id(&usfm_id)
                .ok_or_else(|| AppError::msg(format!("Unknown USFM id {usfm_id} in {source_label}")))?
                .to_string();
            continue;
        }
        if line.starts_with("\\h ") {
            let h = strip_inline_usfm(&line[3..]);
            if name_fr.is_empty() {
                name_fr = h.clone();
            }
            if name_en.is_empty() {
                name_en = h;
            } else if name_fr.is_empty() {
                name_fr = h;
            }
            continue;
        }
        if line.starts_with("\\toc2 ") || line.starts_with("\\mt1 ") {
            let text = strip_inline_usfm(line.split_once(' ').map(|x| x.1).unwrap_or(""));
            if name_en.is_empty() {
                name_en = text.clone();
            }
            if name_fr.is_empty() && !text.is_empty() {
                name_fr = text;
            }
            continue;
        }
        if line.starts_with("\\c ") {
            let ch_str = line[3..].split_whitespace().next().unwrap_or("0");
            chapter = ch_str.parse().unwrap_or(0);
            continue;
        }
        if let Some(level) = heading_level(line) {
            if chapter > 0 {
                let text = strip_inline_usfm(line.split_once(' ').map(|x| x.1).unwrap_or(""));
                let before_verse = verses
                    .iter()
                    .filter(|v| v.chapter == chapter)
                    .map(|v| v.verse)
                    .max()
                    .unwrap_or(0)
                    + 1;
                headings.push(ParsedHeading {
                    osis_id: osis_id.clone(),
                    chapter,
                    before_verse,
                    level,
                    display_text: text,
                });
            }
            continue;
        }
        if chapter == 0 || osis_id.is_empty() {
            continue;
        }
        if line.contains("\\v ") {
            parse_verse_segments(line, chapter, &osis_id, &mut verses);
        }
    }

    if osis_id.is_empty() {
        return Err(AppError::msg(format!("No \\id in {source_label}")));
    }
    if name_en.is_empty() {
        name_en = osis_id.clone();
    }
    if name_fr.is_empty() {
        name_fr = name_en.clone();
    }

    Ok(ParsedBook {
        usfm_id,
        osis_id,
        name_en,
        name_fr,
        headings,
        verses,
    })
}

fn heading_level(line: &str) -> Option<u8> {
    if line.starts_with("\\s1 ") {
        return Some(1);
    }
    if line.starts_with("\\s2 ") {
        return Some(2);
    }
    if line.starts_with("\\s3 ") {
        return Some(3);
    }
    None
}

fn parse_verse_segments(line: &str, chapter: u32, osis_id: &str, verses: &mut Vec<ParsedVerse>) {
    let mut rest = line;
    while let Some(idx) = rest.find("\\v ") {
        rest = &rest[idx + 3..];
        let (label, rem) = split_verse_label(rest);
        let (text_part, next) = match rem.find("\\v ") {
            Some(n) => (&rem[..n], &rem[n..]),
            None => (rem, ""),
        };
        let raw_usfm = text_part.to_string();
        let display_text = strip_inline_usfm(text_part);
        if display_text.is_empty() {
            rest = next;
            continue;
        }
        let verse = parse_verse_number(&label);
        verses.push(ParsedVerse {
            osis_id: osis_id.to_string(),
            chapter,
            verse,
            verse_label: label,
            display_text,
            raw_usfm,
        });
        rest = next;
    }
}

fn split_verse_label(s: &str) -> (String, &str) {
    let s = s.trim_start();
    let end = s
        .char_indices()
        .find(|(_, c)| c.is_whitespace())
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let label = s[..end].to_string();
    (label, s[end..].trim_start())
}

fn parse_verse_number(label: &str) -> u32 {
    let digits: String = label.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(0)
}

pub fn book_meta_defaults(osis: &str) -> (String, String, String) {
    (
        testament_for_osis(osis).to_string(),
        order_index(osis).to_string(),
        osis.to_string(),
    )
}