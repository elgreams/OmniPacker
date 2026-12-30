use crate::template_metadata::TemplateMetadata;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Canonical OmniPacker credit line. Single source of truth on the Rust side;
/// the frontend (main.js) has a matching `OMNIPACKER_CREDIT` constant.
const OMNIPACKER_CREDIT: &str =
    "Made using [url=https://github.com/elgreams/OmniPacker]OmniPacker[/url]";

/// Template block types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TemplateBlock {
    Title { config: TitleConfig },
    Version { config: VersionConfig },
    DepotList { config: DepotListConfig },
    ChecksumList { config: ChecksumListConfig },
    FreeText { config: FreeTextConfig },
    UploadedVersion { config: UploadedVersionConfig },
    AdvertiseOmnipacker {
        #[serde(default)]
        config: AdvertiseConfig,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TitleConfig {
    pub template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionConfig {
    pub template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepotListConfig {
    pub title: Option<String>,
    #[serde(rename = "lineTemplate")]
    pub line_template: String,
    #[serde(rename = "useCodeBlock")]
    pub use_code_block: Option<bool>,
    #[serde(rename = "maxDepots")]
    pub max_depots: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChecksumListConfig {
    pub title: Option<String>,
    #[serde(rename = "lineTemplate")]
    pub line_template: String,
    #[serde(rename = "useCodeBlock")]
    pub use_code_block: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreeTextConfig {
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadedVersionConfig {
    pub template: String,
}

/// Fixed-content "Advertise OmniPacker" block carries no user-editable fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AdvertiseConfig {}

/// Template payload structure matching frontend format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplatePayload {
    pub version: u32,
    pub blocks: Vec<TemplateBlock>,
}

/// A named template profile selected for generation. The frontend resolves the
/// active set of profiles (built-in `standard`/`crew` plus any saved custom
/// ones) and hands their blocks over per job, so the backend does not need to
/// read profile storage at generation time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateProfile {
    pub name: String,
    pub blocks: Vec<TemplateBlock>,
}

/// Renders a template string with metadata values
fn render_template_string(
    template: &str,
    values: &HashMap<String, String>,
) -> String {
    // Single left-to-right pass over the template. The old version replaced
    // each key in turn across the whole string, so a value that itself
    // contained "{{other_token}}" (e.g. a store description or custom free
    // text) was expanded again or not depending on HashMap iteration order,
    // which is random per run. Values are now inserted verbatim, exactly like
    // the JS renderer, and unknown tokens are left as-is.
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let key = &after[..end];
        match values.get(key.trim()) {
            Some(value) => out.push_str(value),
            None => out.push_str(&rest[start..start + 2 + end + 2]),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Gets the block type name for spacing logic
fn block_type_name(block: &TemplateBlock) -> &'static str {
    match block {
        TemplateBlock::Title { .. } => "title",
        TemplateBlock::Version { .. } => "version",
        TemplateBlock::DepotList { .. } => "depot_list",
        TemplateBlock::ChecksumList { .. } => "checksum_list",
        TemplateBlock::FreeText { .. } => "free_text",
        TemplateBlock::UploadedVersion { .. } => "uploaded_version",
        TemplateBlock::AdvertiseOmnipacker { .. } => "advertise_omnipacker",
    }
}

/// Wraps list lines in a spoiler, optionally as a code block.
fn render_spoiler(title: &str, lines: &[String], use_code: bool) -> String {
    let body = lines.join("\n");
    if use_code {
        format!("[spoiler={title}]\n[code=text]{body}[/code]\n[/spoiler]")
    } else {
        format!("[spoiler={title}]\n{body}\n[/spoiler]")
    }
}

/// Whether any selected profile shows checksums, i.e. has a checksum list or
/// uses `{{sha256}}` in a text field. Hashing is skipped when nothing needs it.
pub fn profiles_use_checksums(profiles: &[TemplateProfile]) -> bool {
    let sha256_only = HashMap::from([("sha256".to_string(), String::new())]);
    let uses_token = |text: &str| render_template_string(text, &sha256_only) != text;
    profiles.iter().flat_map(|profile| &profile.blocks).any(|block| match block {
        TemplateBlock::ChecksumList { .. } => true,
        TemplateBlock::Title { config } => uses_token(&config.template),
        TemplateBlock::Version { config } => uses_token(&config.template),
        TemplateBlock::UploadedVersion { config } => uses_token(&config.template),
        TemplateBlock::FreeText { config } => uses_token(&config.text),
        TemplateBlock::DepotList { .. } | TemplateBlock::AdvertiseOmnipacker { .. } => false,
    })
}

/// Renders a complete template with metadata
pub fn render_template(
    blocks: &[TemplateBlock],
    metadata: &TemplateMetadata,
) -> Result<String, String> {
    // Each part keeps its block type: a block can be left out (see
    // ChecksumList), so positions here don't always line up with `blocks`.
    let mut output_parts: Vec<(&'static str, String)> = Vec::new();

    // Build base values for single-field tokens
    let mut base_values = HashMap::new();
    base_values.insert("game_name".to_string(), metadata.game_name.clone());
    base_values.insert("os".to_string(), metadata.os.clone());
    base_values.insert("branch".to_string(), metadata.branch.clone());
    base_values.insert("build_datetime_utc".to_string(), metadata.build_datetime_utc.clone());
    base_values.insert("build_id".to_string(), metadata.build_id.clone());
    base_values.insert("app_id".to_string(), metadata.app_id.clone());
    base_values.insert("game_description".to_string(), metadata.game_description.clone());
    base_values.insert("website".to_string(), metadata.website.clone());
    base_values.insert("username".to_string(), metadata.username.clone());
    base_values.insert("upload_date".to_string(), metadata.upload_date.clone());
    base_values.insert("upload_datetime_utc".to_string(), metadata.upload_datetime_utc.clone());
    base_values.insert("primary_depot_id".to_string(), metadata.primary_depot_id.clone());
    base_values.insert("primary_manifest_id".to_string(), metadata.primary_manifest_id.clone());
    base_values.insert("sha256".to_string(), metadata.sha256.clone());

    for block in blocks {
        let part = match block {
            TemplateBlock::Title { config } => {
                render_template_string(&config.template, &base_values)
            }

            TemplateBlock::Version { config } => {
                render_template_string(&config.template, &base_values)
            }

            TemplateBlock::UploadedVersion { config } => {
                render_template_string(&config.template, &base_values)
            }

            TemplateBlock::FreeText { config } => {
                render_template_string(&config.text, &base_values)
            }

            TemplateBlock::AdvertiseOmnipacker { .. } => OMNIPACKER_CREDIT.to_string(),

            TemplateBlock::DepotList { config } => {
                let max_depots = config.max_depots.unwrap_or(100);
                let depots_to_show = metadata.depots.iter().take(max_depots);

                let title = config
                    .title
                    .as_deref()
                    .filter(|title| !title.is_empty())
                    .unwrap_or("Depots");
                let use_code = config.use_code_block.unwrap_or(false);

                let mut lines = Vec::new();
                for depot in depots_to_show {
                    let mut depot_values = HashMap::new();
                    depot_values.insert("depot_id".to_string(), depot.depot_id.clone());
                    depot_values.insert("depot_name".to_string(), depot.depot_name.clone());
                    depot_values.insert("manifest_id".to_string(), depot.manifest_id.clone());

                    let rendered = render_template_string(&config.line_template, &depot_values);
                    lines.push(rendered);
                }

                render_spoiler(title, &lines, use_code)
            }

            TemplateBlock::ChecksumList { config } => {
                if metadata.checksums.is_empty() {
                    continue;
                }

                let title = config
                    .title
                    .as_deref()
                    .filter(|title| !title.is_empty())
                    .unwrap_or("Checksums (SHA-256)");

                let mut lines = Vec::new();
                for checksum in &metadata.checksums {
                    let checksum_values = HashMap::from([
                        ("file_name".to_string(), checksum.file_name.clone()),
                        ("sha256".to_string(), checksum.sha256.clone()),
                    ]);
                    lines.push(render_template_string(&config.line_template, &checksum_values));
                }

                render_spoiler(title, &lines, config.use_code_block.unwrap_or(false))
            }
        };
        output_parts.push((block_type_name(block), part));
    }

    // Join parts with proper spacing (matching frontend logic)
    let mut output = String::new();
    for i in 0..output_parts.len() {
        let (current_type, part) = &output_parts[i];
        output.push_str(part);

        if let Some((next_type, _)) = output_parts.get(i + 1) {
            // Match CS.RIN-style spacing between default blocks
            let is_spoiler = |block_type: &str| matches!(block_type, "depot_list" | "checksum_list");
            let separator = if *current_type == "version" && is_spoiler(next_type) {
                "\n\n"
            } else if is_spoiler(current_type) && *next_type == "uploaded_version" {
                ""
            } else {
                "\n"
            };

            output.push_str(separator);
        }
    }

    Ok(output)
}

/// Creates default template blocks matching frontend defaults
pub fn create_default_template() -> Vec<TemplateBlock> {
    vec![
        TemplateBlock::Title {
            config: TitleConfig {
                template: "[url=][color=white][b]{{game_name}} [{{os}}] [Branch: {{branch}}] (Clean Steam Files)[/b][/color][/url]".to_string(),
            },
        },
        TemplateBlock::Version {
            config: VersionConfig {
                template: "[size=85][color=white][b]Version:[/b] [i]{{build_datetime_utc}} [Build {{build_id}}][/i][/color][/size]".to_string(),
            },
        },
        TemplateBlock::DepotList {
            config: DepotListConfig {
                title: Some("\"[color=white]Depots & Manifests[/color]\"".to_string()),
                line_template: "{{depot_id}} - {{depot_name}} [Manifest {{manifest_id}}]".to_string(),
                use_code_block: Some(true),
                max_depots: Some(100),
            },
        },
        TemplateBlock::UploadedVersion {
            config: UploadedVersionConfig {
                template: "[color=white][b]Uploaded version:[/b] [i]{{build_datetime_utc}} [Build {{build_id}}][/i][/color]".to_string(),
            },
        },
    ]
}

/// Creates the "crew" preset: a store-style release post mirroring the layout of
/// SuperSteamPacker's Upload Crew output. The standard depot/version blocks are
/// reused; the store header (image, description, download links) lives in a
/// single FreeText block and pulls the crew tokens (app_id,
/// game_description, website, username). Kept in sync with the
/// frontend `createCrewTemplate` in main.js.
///
/// Not referenced in production paths: the frontend always persists the active
/// block list to backend storage, so generation reads those blocks directly.
/// This mirrors the frontend preset as the canonical Rust-side definition and is
/// exercised by tests.
#[allow(dead_code)]
pub fn create_crew_template() -> Vec<TemplateBlock> {
    vec![
        TemplateBlock::FreeText {
            config: FreeTextConfig {
                text: CREW_HEADER_FREETEXT.to_string(),
            },
        },
        TemplateBlock::DepotList {
            config: DepotListConfig {
                title: Some("\"[color=white]Depots & Manifests[/color]\"".to_string()),
                line_template: "{{depot_id}} - {{depot_name}} [Manifest {{manifest_id}}]".to_string(),
                use_code_block: Some(true),
                max_depots: Some(100),
            },
        },
        TemplateBlock::UploadedVersion {
            config: UploadedVersionConfig {
                template: "[color=white][b]Uploaded version:[/b] [i]{{build_datetime_utc}} [Build {{build_id}}][/i][/color]".to_string(),
            },
        },
    ]
}

/// Store-header FreeText body for the crew preset. `{{upload_date}}` is fed by
/// the global "Upload date" setting (manual text or today's date).
const CREW_HEADER_FREETEXT: &str = "[img]https://steamcdn-a.akamaihd.net/steam/apps/{{app_id}}/header.jpg[/img]\n\n\n[color=red][b]About This Game:[/b][/color]\n[img]https://steamstore-a.akamaihd.net/public/images/v6/maincol_gradient_rule.png[/img]\n{{game_description}}\n\n[color=red][b]Official Site:[/b][/color]\n[url]https://store.steampowered.com/app/{{app_id}}/[/url]\n[url]{{website}}[/url]\n\n[color=red][b]Download Links:[/b][/color]\n[list][color=yellow][b]Mirror 1[/b][/color]\n[url=][color=cyan]{{game_name}}[/color] | [color=#FF8000]{{upload_date}}[/color][/url] [i]< uploaded by {{username}} >[/i][/list]\n\n\n[color=red][b]{{game_name}}[/b][/color]";

/// Derives the sibling `.txt` path for the template alongside an output.
///
/// This is purely string-based: it does NOT probe the filesystem. The output
/// path is either a packed directory name (e.g. `Game.Build.123.Win64.Public`)
/// or a `.7z` archive, and the template `.txt` always sits next to it.
///
/// We must not rely on `Path::is_dir()` (the directory may already be gone after
/// compression) nor on `Path::extension()` (the dotted folder name makes the
/// "extension" the branch token like `Public`, not `7z`). Both of those caused
/// "Output path must be a directory or .7z file" failures. Instead: strip a
/// trailing `.7z` if present, otherwise keep the whole name, then append `.txt`.
///
/// When `suffix` is `Some`, it is inserted before `.txt` (e.g. `<base>.crew.txt`)
/// so multiple selected profiles each get their own non-colliding file. A single
/// profile passes `None` and keeps the historical `<base>.txt` name.
fn derive_template_txt_path(
    output_path: &Path,
    suffix: Option<&str>,
) -> Result<PathBuf, String> {
    let file_name = output_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("Invalid output path")?;

    let base = file_name
        .strip_suffix(".7z")
        .or_else(|| file_name.strip_suffix(".7Z"))
        .unwrap_or(file_name);

    let new_name = match suffix {
        Some(suffix) => format!("{}.{}.txt", base, suffix),
        None => format!("{}.txt", base),
    };
    Ok(output_path.with_file_name(new_name))
}

/// Sanitizes a profile name for use as a filename suffix, matching the
/// frontend's `sanitizeProfileFilename`. Keeps alphanumerics, dash, and
/// underscore; everything else becomes `_`.
fn sanitize_profile_suffix(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Writes one rendered `.txt` per selected profile next to the output.
///
/// A single profile produces `<base>.txt` (unchanged historical behavior); two
/// or more produce `<base>.<profile>.txt` each so they do not collide. An empty
/// profile list falls back to a single default-template `<base>.txt`.
pub fn write_template_files(
    output_path: &Path,
    metadata: &TemplateMetadata,
    profiles: &[TemplateProfile],
) -> Result<(), String> {
    if profiles.is_empty() {
        let default_blocks = create_default_template();
        let rendered = render_template(&default_blocks, metadata)?;
        let txt_path = derive_template_txt_path(output_path, None)?;
        return fs::write(&txt_path, rendered)
            .map_err(|e| format!("Failed to write template file: {}", e));
    }

    let multiple = profiles.len() > 1;
    for profile in profiles {
        let rendered = render_template(&profile.blocks, metadata)?;
        let suffix = if multiple {
            Some(sanitize_profile_suffix(&profile.name))
        } else {
            None
        };
        let txt_path = derive_template_txt_path(output_path, suffix.as_deref())?;
        fs::write(&txt_path, rendered)
            .map_err(|e| format!("Failed to write template file: {}", e))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template_metadata::{TemplateChecksum, TemplateDepot};

    #[test]
    fn values_are_inserted_verbatim_never_re_expanded() {
        // Regression: a value containing a token was expanded or not depending
        // on HashMap order (random per process). Must be stable and literal.
        let mut values = HashMap::new();
        values.insert("game_description".to_string(), "Use {{username}} here".to_string());
        values.insert("username".to_string(), "packer".to_string());
        for _ in 0..50 {
            assert_eq!(
                render_template_string("{{game_description}} by {{username}}", &values),
                "Use {{username}} here by packer"
            );
        }
        // Unknown tokens and unterminated braces pass through untouched.
        assert_eq!(render_template_string("a {{nope}} b {{ c", &values), "a {{nope}} b {{ c");
    }

    #[test]
    fn test_render_template_string() {
        let mut values = HashMap::new();
        values.insert("game_name".to_string(), "Test Game".to_string());
        values.insert("os".to_string(), "Win64".to_string());

        let template = "Game: {{game_name}} OS: {{os}}";
        let result = render_template_string(template, &values);

        assert_eq!(result, "Game: Test Game OS: Win64");
    }

    #[test]
    fn test_render_template() {
        let metadata = TemplateMetadata {
            game_name: "Balatro".to_string(),
            os: "Win64".to_string(),
            branch: "Public".to_string(),
            build_datetime_utc: "February 24, 2025 - 22:02:36 UTC".to_string(),
            build_id: "18674832".to_string(),
            app_id: "2379780".to_string(),
            game_description: "A roguelike deckbuilder.".to_string(),
            website: "https://www.playbalatro.com".to_string(),
            username: String::new(),
            upload_date: String::new(),
            upload_datetime_utc: String::new(),
            primary_depot_id: String::new(),
            primary_manifest_id: String::new(),
            sha256: String::new(),
            checksums: Vec::new(),
            depots: vec![
                TemplateDepot {
                    depot_id: "2923300".to_string(),
                    depot_name: "Balatro Content".to_string(),
                    manifest_id: "4851806656204679952".to_string(),
                },
            ],
        };

        let blocks = vec![
            TemplateBlock::Title {
                config: TitleConfig {
                    template: "{{game_name}} [{{os}}]".to_string(),
                },
            },
            TemplateBlock::DepotList {
                config: DepotListConfig {
                    title: Some("Test Depots".to_string()),
                    line_template: "{{depot_name}}: {{manifest_id}}".to_string(),
                    use_code_block: Some(false),
                    max_depots: Some(100),
                },
            },
        ];

        let result = render_template(&blocks, &metadata).unwrap();
        assert!(result.contains("Balatro [Win64]"));
        assert!(result.contains("[spoiler=Test Depots]"));
        assert!(result.contains("Balatro Content: 4851806656204679952"));
    }

    #[test]
    fn test_primary_depot_tokens_resolve_in_single_field_block() {
        // The scalar {{primary_depot_id}}/{{primary_manifest_id}} tokens must
        // resolve inside a single-render block (here a Title), unlike the
        // per-depot {{depot_id}}/{{manifest_id}} that only loop in a DepotList.
        let mut metadata = sample_metadata();
        metadata.primary_depot_id = "2379781".to_string();
        metadata.primary_manifest_id = "4851806656204679952".to_string();

        let blocks = vec![TemplateBlock::Title {
            config: TitleConfig {
                template: "Depot {{primary_depot_id}} Manifest {{primary_manifest_id}}".to_string(),
            },
        }];

        let result = render_template(&blocks, &metadata).unwrap();
        assert_eq!(result, "Depot 2379781 Manifest 4851806656204679952");
    }

    #[test]
    fn test_crew_template_renders_store_tokens() {
        let mut metadata = TemplateMetadata {
            game_name: "Balatro".to_string(),
            os: "Win64".to_string(),
            branch: "Public".to_string(),
            build_datetime_utc: "February 24, 2025 - 22:02:36 UTC".to_string(),
            build_id: "18674832".to_string(),
            app_id: "2379780".to_string(),
            game_description: "A roguelike deckbuilder.".to_string(),
            website: "https://www.playbalatro.com".to_string(),
            username: String::new(),
            upload_date: String::new(),
            upload_datetime_utc: String::new(),
            primary_depot_id: String::new(),
            primary_manifest_id: String::new(),
            sha256: String::new(),
            checksums: Vec::new(),
            depots: vec![TemplateDepot {
                depot_id: "2379781".to_string(),
                depot_name: "Balatro".to_string(),
                manifest_id: "4851806656204679952".to_string(),
            }],
        };
        metadata.set_uploader("packer".to_string());
        metadata.set_upload_date("June 25, 2026".to_string());

        let rendered = render_template(&create_crew_template(), &metadata).unwrap();
        // Crew tokens resolve.
        assert!(rendered.contains("steam/apps/2379780/header.jpg"));
        assert!(rendered.contains("A roguelike deckbuilder."));
        assert!(rendered.contains("https://www.playbalatro.com"));
        assert!(rendered.contains("uploaded by packer"));
        // The upload-date token resolves from the global setting.
        assert!(rendered.contains("June 25, 2026"));
        assert!(!rendered.contains("{{upload_date}}"));
        // Depot list still renders.
        assert!(rendered.contains("4851806656204679952"));
    }

    #[test]
    fn test_advertise_omnipacker_renders_credit_line() {
        let metadata = TemplateMetadata {
            game_name: "Balatro".to_string(),
            os: "Win64".to_string(),
            branch: "Public".to_string(),
            build_datetime_utc: "February 24, 2025 - 22:02:36 UTC".to_string(),
            build_id: "18674832".to_string(),
            app_id: "2379780".to_string(),
            game_description: "A roguelike deckbuilder.".to_string(),
            website: "https://www.playbalatro.com".to_string(),
            username: String::new(),
            upload_date: String::new(),
            upload_datetime_utc: String::new(),
            primary_depot_id: String::new(),
            primary_manifest_id: String::new(),
            sha256: String::new(),
            checksums: Vec::new(),
            depots: vec![],
        };

        let blocks = vec![TemplateBlock::AdvertiseOmnipacker {
            config: AdvertiseConfig {},
        }];

        let result = render_template(&blocks, &metadata).unwrap();
        assert_eq!(result, OMNIPACKER_CREDIT);
    }

    #[test]
    fn test_default_template_does_not_include_credit() {
        // The credit line is no longer part of the built-in default; it is only
        // available as the selectable "Advertise OmniPacker" block.
        let metadata = TemplateMetadata {
            game_name: "Balatro".to_string(),
            os: "Win64".to_string(),
            branch: "Public".to_string(),
            build_datetime_utc: "February 24, 2025 - 22:02:36 UTC".to_string(),
            build_id: "18674832".to_string(),
            app_id: "2379780".to_string(),
            game_description: "A roguelike deckbuilder.".to_string(),
            website: "https://www.playbalatro.com".to_string(),
            username: String::new(),
            upload_date: String::new(),
            upload_datetime_utc: String::new(),
            primary_depot_id: String::new(),
            primary_manifest_id: String::new(),
            sha256: String::new(),
            checksums: Vec::new(),
            depots: vec![TemplateDepot {
                depot_id: "2923300".to_string(),
                depot_name: "Balatro Content".to_string(),
                manifest_id: "4851806656204679952".to_string(),
            }],
        };

        let rendered = render_template(&create_default_template(), &metadata).unwrap();
        assert!(!rendered.contains("OmniPacker"));
    }

    #[test]
    fn test_derive_txt_path_dotted_directory() {
        // The packed output folder name has dots; the trailing token (`Public`)
        // must NOT be treated as a file extension. Regression for
        // "Output path must be a directory or .7z file".
        let dir = PathBuf::from("/out/Garrys.Mod.Build.23150004.Win64.Public");
        let txt = derive_template_txt_path(&dir, None).unwrap();
        assert_eq!(
            txt,
            PathBuf::from("/out/Garrys.Mod.Build.23150004.Win64.Public.txt")
        );
    }

    #[test]
    fn test_derive_txt_path_7z_archive() {
        let archive = PathBuf::from("/out/Garrys.Mod.Build.23150004.Win64.Public.7z");
        let txt = derive_template_txt_path(&archive, None).unwrap();
        assert_eq!(
            txt,
            PathBuf::from("/out/Garrys.Mod.Build.23150004.Win64.Public.txt")
        );
    }

    #[test]
    fn test_derive_txt_path_7z_uppercase() {
        let archive = PathBuf::from("/out/Game.7Z");
        let txt = derive_template_txt_path(&archive, None).unwrap();
        assert_eq!(txt, PathBuf::from("/out/Game.txt"));
    }

    #[test]
    fn test_derive_txt_path_plain_name() {
        let dir = PathBuf::from("/out/Game");
        let txt = derive_template_txt_path(&dir, None).unwrap();
        assert_eq!(txt, PathBuf::from("/out/Game.txt"));
    }

    /// Creates a unique temporary directory for a test and returns its path.
    fn temp_dir(label: &str) -> PathBuf {
        let mut dir = std::env::temp_dir();
        let unique = format!(
            "omnipacker_tmpl_{}_{}",
            label,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        dir.push(unique);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn sample_metadata() -> TemplateMetadata {
        TemplateMetadata {
            game_name: "Balatro".to_string(),
            os: "Win64".to_string(),
            branch: "Public".to_string(),
            build_datetime_utc: "February 24, 2025 - 22:02:36 UTC".to_string(),
            build_id: "18674832".to_string(),
            app_id: "2379780".to_string(),
            game_description: "A roguelike deckbuilder.".to_string(),
            website: "https://www.playbalatro.com".to_string(),
            username: String::new(),
            upload_date: String::new(),
            upload_datetime_utc: String::new(),
            primary_depot_id: String::new(),
            primary_manifest_id: String::new(),
            sha256: String::new(),
            checksums: Vec::new(),
            depots: vec![TemplateDepot {
                depot_id: "2923300".to_string(),
                depot_name: "Balatro Content".to_string(),
                manifest_id: "4851806656204679952".to_string(),
            }],
        }
    }

    #[test]
    fn test_write_template_file_dotted_directory() {
        // End-to-end: the dotted output folder name that previously errored must
        // now produce a sibling .txt with rendered content actually on disk.
        let root = temp_dir("write_dir");
        let output_dir = root.join("Balatro.Build.18674832.Win64.Public");
        fs::create_dir_all(&output_dir).unwrap();

        write_template_files(&output_dir, &sample_metadata(), &[]).unwrap();

        let expected_txt = root.join("Balatro.Build.18674832.Win64.Public.txt");
        assert!(expected_txt.is_file(), "template .txt was not written");
        let contents = fs::read_to_string(&expected_txt).unwrap();
        assert!(contents.contains("Balatro"));
        assert!(contents.contains("4851806656204679952"));

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn test_write_template_file_7z_archive() {
        // The .7z path: the directory has already been removed by compression,
        // so only the archive path exists. The .txt must still land beside it.
        let root = temp_dir("write_7z");
        let archive = root.join("Balatro.Build.18674832.Win64.Public.7z");

        write_template_files(&archive, &sample_metadata(), &[]).unwrap();

        let expected_txt = root.join("Balatro.Build.18674832.Win64.Public.txt");
        assert!(expected_txt.is_file(), "template .txt was not written");
        let contents = fs::read_to_string(&expected_txt).unwrap();
        assert!(contents.contains("Balatro"));

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn test_write_template_files_single_profile_no_suffix() {
        // A single selected profile keeps the historical <base>.txt name (no
        // profile suffix), so existing single-profile output is unchanged.
        let root = temp_dir("write_single");
        let output_dir = root.join("Balatro.Build.18674832.Win64.Public");
        fs::create_dir_all(&output_dir).unwrap();

        let profiles = vec![TemplateProfile {
            name: "standard".to_string(),
            blocks: create_default_template(),
        }];
        write_template_files(&output_dir, &sample_metadata(), &profiles).unwrap();

        let expected_txt = root.join("Balatro.Build.18674832.Win64.Public.txt");
        assert!(expected_txt.is_file(), "single-profile .txt was not written");
        // The suffixed variant must NOT exist for a single profile.
        let suffixed = root.join("Balatro.Build.18674832.Win64.Public.standard.txt");
        assert!(!suffixed.exists(), "single profile should not be suffixed");

        fs::remove_dir_all(&root).ok();
    }

    /// JS↔Rust parity: renders every case in tests/template_parity.json and
    /// asserts byte-identical output with the fixture's `expected` strings.
    /// The JS side (scripts/check-template-parity.mjs) runs the same fixture
    /// against src/template_engine.js, so if both sides pass, the two renderer
    /// implementations agree. If you change the engine, change BOTH and update
    /// the fixture deliberately.
    #[test]
    fn test_js_rust_template_parity_fixture() {
        let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/template_parity.json");
        let raw = fs::read_to_string(&fixture_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", fixture_path.display()));
        let fixture: serde_json::Value = serde_json::from_str(&raw).unwrap();

        let m = &fixture["metadata"];
        let s = |key: &str| m[key].as_str().unwrap().to_string();
        let mut metadata = TemplateMetadata {
            game_name: s("game_name"),
            os: s("os"),
            branch: s("branch"),
            build_datetime_utc: s("build_datetime_utc"),
            build_id: s("build_id"),
            app_id: s("app_id"),
            game_description: s("game_description"),
            website: s("website"),
            username: s("username"),
            upload_date: s("upload_date"),
            upload_datetime_utc: s("upload_datetime_utc"),
            primary_depot_id: s("primary_depot_id"),
            primary_manifest_id: s("primary_manifest_id"),
            depots: m["depots"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| TemplateDepot {
                    depot_id: d["depot_id"].as_str().unwrap().to_string(),
                    depot_name: d["depot_name"].as_str().unwrap().to_string(),
                    manifest_id: d["manifest_id"].as_str().unwrap().to_string(),
                })
                .collect(),
            sha256: String::new(),
            checksums: Vec::new(),
        };

        for case in fixture["cases"].as_array().unwrap() {
            // Checksums vary per case (none, one file, split volumes). Going
            // through set_checksums also pins when `{{sha256}}` is filled.
            metadata.set_checksums(
                case["checksums"]
                    .as_array()
                    .map(Vec::as_slice)
                    .unwrap_or_default()
                    .iter()
                    .map(|c| TemplateChecksum {
                        file_name: c["file_name"].as_str().unwrap().to_string(),
                        sha256: c["sha256"].as_str().unwrap().to_string(),
                    })
                    .collect(),
            );
            let name = case["name"].as_str().unwrap();
            let blocks: Vec<TemplateBlock> =
                serde_json::from_value(case["blocks"].clone())
                    .unwrap_or_else(|e| panic!("case {name}: bad blocks: {e}"));
            let expected = case["expected"].as_str().unwrap();
            let rendered = render_template(&blocks, &metadata)
                .unwrap_or_else(|e| panic!("case {name}: render failed: {e}"));
            assert_eq!(rendered, expected, "parity mismatch in case {name}");
        }
    }

    #[test]
    fn profiles_use_checksums_only_when_something_shows_them() {
        let profile = |blocks| vec![TemplateProfile { name: "p".to_string(), blocks }];
        let free_text = |text: &str| {
            profile(vec![TemplateBlock::FreeText {
                config: FreeTextConfig { text: text.to_string() },
            }])
        };

        // The built-ins must never make every job pay for hashing.
        assert!(!profiles_use_checksums(&[]));
        assert!(!profiles_use_checksums(&profile(create_default_template())));
        assert!(!profiles_use_checksums(&profile(create_crew_template())));
        assert!(!profiles_use_checksums(&free_text("sha256 of {{game_name}}")));

        assert!(profiles_use_checksums(&free_text("Hash: {{ sha256 }}")));
        assert!(profiles_use_checksums(&profile(vec![TemplateBlock::ChecksumList {
            config: ChecksumListConfig {
                title: None,
                line_template: "{{file_name}}".to_string(),
                use_code_block: None,
            },
        }])));
    }

    #[test]
    fn test_write_template_files_multiple_profiles_suffixed() {
        // Two or more selected profiles each get a <base>.<profile>.txt so they
        // do not collide. The profile name is sanitized for the filename.
        let root = temp_dir("write_multi");
        let archive = root.join("Balatro.Build.18674832.Win64.Public.7z");

        let profiles = vec![
            TemplateProfile {
                name: "standard".to_string(),
                blocks: create_default_template(),
            },
            TemplateProfile {
                name: "my crew!".to_string(),
                blocks: create_crew_template(),
            },
        ];
        write_template_files(&archive, &sample_metadata(), &profiles).unwrap();

        let standard_txt = root.join("Balatro.Build.18674832.Win64.Public.standard.txt");
        let crew_txt = root.join("Balatro.Build.18674832.Win64.Public.my_crew_.txt");
        assert!(standard_txt.is_file(), "standard profile .txt missing");
        assert!(crew_txt.is_file(), "sanitized crew profile .txt missing");
        // The unsuffixed name must NOT exist when multiple profiles are written.
        let unsuffixed = root.join("Balatro.Build.18674832.Win64.Public.txt");
        assert!(!unsuffixed.exists(), "multi profiles should be suffixed");

        fs::remove_dir_all(&root).ok();
    }
}
