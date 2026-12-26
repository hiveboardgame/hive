use crate::{
    common::{parse_locale, request_locale},
    i18n::*,
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};

use actix_web::{get, http::header, web, HttpResponse, Responder};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use leptos::prelude::LeptosOptions;
use sha2::{Digest, Sha256};

const SERVICE_WORKER_TEMPLATE: &str = include_str!("sw-template.js");
const CACHE_NAME_PLACEHOLDER: &str = "__HIVE_CACHE_NAME__";
const PACKAGE_PRECACHE_PLACEHOLDER: &str = "__HIVE_PACKAGE_PRECACHE__";
const GAMEPLAY_WASM_PLACEHOLDER: &str = "__HIVE_GAMEPLAY_WASM__";
const CACHE_FIRST_PLACEHOLDER: &str = "__HIVE_CACHE_FIRST__";

#[get("/assets/site.webmanifest")]
pub async fn manifest_redirect(request: actix_web::HttpRequest) -> HttpResponse {
    let locale = request_locale(&request);
    HttpResponse::TemporaryRedirect()
        .insert_header((
            header::LOCATION,
            format!("/manifest.webmanifest?lang={locale}"),
        ))
        .finish()
}

#[get("/manifest.webmanifest")]
pub async fn localized_manifest(
    query: web::Query<std::collections::HashMap<String, String>>,
) -> HttpResponse {
    let locale = parse_locale(query.get("lang").map(String::as_str).unwrap_or_default());
    static MANIFEST: LazyLock<Result<serde_json::Value, serde_json::Error>> =
        LazyLock::new(|| serde_json::from_str(include_str!("../../assets/site.webmanifest")));
    let mut manifest = match &*MANIFEST {
        Ok(manifest) => manifest.clone(),
        Err(error) => {
            log::error!("Invalid embedded web manifest: {error}");
            return HttpResponse::InternalServerError().finish();
        }
    };
    manifest["description"] =
        serde_json::Value::String(td_string!(locale, common.app_description).to_string());
    manifest["lang"] = serde_json::Value::String(locale.to_string());
    let shortcut_names = [
        td_string!(locale, common.profile),
        td_string!(locale, header.learn.archive),
        td_string!(locale, header.learn.analysis),
    ];
    if let Some(shortcuts) = manifest["shortcuts"].as_array_mut() {
        for (shortcut, name) in shortcuts.iter_mut().zip(shortcut_names) {
            shortcut["name"] = serde_json::Value::String(name.to_string());
        }
    }
    HttpResponse::Ok()
        .insert_header((header::CONTENT_TYPE, "application/manifest+json"))
        .insert_header((header::CACHE_CONTROL, "public, max-age=0, must-revalidate"))
        .body(manifest.to_string())
}

#[derive(Clone)]
pub struct PwaManifest {
    pub cache_version: String,
    assets: Vec<String>,
    worker_script: String,
}

#[derive(Clone)]
pub struct PwaDocumentAssets {
    pub apple_touch_icon_href: String,
    pub pwa_script_src: String,
}

impl PwaManifest {
    pub fn from_options(options: &LeptosOptions) -> Self {
        let asset_entries = collect_assets(&options.site_root);
        let cache_version = cache_version(&asset_entries);
        let assets = asset_entries
            .into_iter()
            .map(|(asset, _)| asset)
            .collect::<Vec<_>>();
        let gameplay_wasm = if options.hash_files {
            read_split_manifest(options)
                .and_then(|manifest| gameplay_wasm(&manifest, &assets))
                .unwrap_or_else(|| {
                    log::warn!("No gameplay WASM found in the split manifest; the service worker will not prefetch it");
                    Vec::new()
                })
        } else {
            Vec::new()
        };
        let worker_script =
            render_worker_script(&cache_version, &assets, &gameplay_wasm, options.hash_files);

        Self {
            cache_version,
            assets,
            worker_script,
        }
    }

    pub fn assets(&self) -> &[String] {
        &self.assets
    }

    pub fn worker_script(&self) -> String {
        self.worker_script.clone()
    }

    pub fn document_assets(&self) -> PwaDocumentAssets {
        PwaDocumentAssets::from_cache_version(&self.cache_version)
    }
}

impl PwaDocumentAssets {
    fn from_cache_version(cache_version: &str) -> Self {
        Self {
            apple_touch_icon_href: versioned_pwa_asset_path(
                "/assets/android-chrome-192x192.png",
                cache_version,
            ),
            pwa_script_src: versioned_pwa_asset_path("/assets/js/pwa.js", cache_version),
        }
    }
}

fn read_split_manifest(options: &LeptosOptions) -> Option<String> {
    let hash_path = std::env::current_exe()
        .ok()?
        .with_file_name(options.hash_file.as_ref());
    let hashes = fs::read_to_string(hash_path).ok()?;
    let hash = hashes
        .lines()
        .find_map(|line| line.strip_prefix("manifest:"))?
        .trim();
    let manifest = Path::new(options.site_root.as_ref())
        .join(options.site_pkg_dir.as_ref())
        .join(format!("__wasm_split_manifest.{hash}.json"));
    fs::read_to_string(manifest).ok()
}

fn gameplay_wasm(manifest: &str, assets: &[String]) -> Option<Vec<String>> {
    let splits: HashMap<String, Vec<String>> = serde_json::from_str(manifest).ok()?;
    let (_, gameplay) = splits
        .into_iter()
        .find(|(route, _)| route.starts_with("render_game_"))?;
    Some(
        gameplay
            .into_iter()
            .map(|stem| format!("/pkg/{stem}.wasm"))
            .filter(|url| assets.contains(url))
            .collect(),
    )
}

fn render_worker_script(
    cache_version: &str,
    assets: &[String],
    gameplay_wasm: &[String],
    cache_first: bool,
) -> String {
    let cache_name = serde_json::to_string(&format!("hivegame-cache-{cache_version}"))
        .expect("serializes cache name");
    let precache: Vec<_> = assets
        .iter()
        .filter(|asset| asset.starts_with("/pkg/"))
        .filter(|asset| {
            let file = asset.trim_start_matches("/pkg/");
            !(file.ends_with(".wasm") && (file.starts_with("split_") || file.starts_with("chunk_")))
        })
        .collect();
    let precache = serde_json::to_string(&precache).expect("serializes package precache");
    let gameplay_wasm = serde_json::to_string(gameplay_wasm).expect("serializes gameplay WASM");
    let worker_script = SERVICE_WORKER_TEMPLATE
        .replace(CACHE_NAME_PLACEHOLDER, &cache_name)
        .replace(PACKAGE_PRECACHE_PLACEHOLDER, &precache)
        .replace(GAMEPLAY_WASM_PLACEHOLDER, &gameplay_wasm)
        .replace(CACHE_FIRST_PLACEHOLDER, &cache_first.to_string());

    debug_assert!(!worker_script.contains(CACHE_NAME_PLACEHOLDER));
    debug_assert!(!worker_script.contains(PACKAGE_PRECACHE_PLACEHOLDER));
    debug_assert!(!worker_script.contains(GAMEPLAY_WASM_PLACEHOLDER));
    debug_assert!(!worker_script.contains(CACHE_FIRST_PLACEHOLDER));

    worker_script
}

fn versioned_pwa_asset_path(path: &str, version: &str) -> String {
    if version.is_empty() {
        path.to_string()
    } else {
        format!("{path}?v={version}")
    }
}

#[get("/pwa-cache")]
pub async fn cache(pwa_manifest: web::Data<PwaManifest>) -> impl Responder {
    HttpResponse::Ok()
        .insert_header((header::CACHE_CONTROL, "no-cache"))
        .json(pwa_manifest.assets())
}

#[get("/assets/js/sw.js")]
pub async fn worker(pwa_manifest: web::Data<PwaManifest>) -> impl Responder {
    HttpResponse::Ok()
        .insert_header((header::CACHE_CONTROL, "no-cache"))
        .insert_header((
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        ))
        .insert_header(("Service-Worker-Allowed", "/"))
        .body(pwa_manifest.worker_script())
}

fn collect_assets(site_root: &str) -> Vec<(String, PathBuf)> {
    let mut assets = walkdir::WalkDir::new(site_root)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let path = entry.into_path();
            (
                path_to_uri(site_root, path.to_str().unwrap_or_default()),
                path,
            )
        })
        // Compression is negotiated for the canonical URL. Sidecars and build
        // metadata must not become independent service-worker downloads.
        .filter(|(uri, path)| {
            let extension = path.extension().and_then(|extension| extension.to_str());
            !matches!(extension, Some("br" | "gz"))
                && (!uri.starts_with("/pkg/") || matches!(extension, Some("js" | "css" | "wasm")))
        })
        .collect::<Vec<_>>();

    assets.sort_by(|left, right| left.0.cmp(&right.0));
    assets
}

fn cache_version(asset_entries: &[(String, PathBuf)]) -> String {
    let mut hasher = Sha256::new();
    // A worker policy change must also retire caches made under the old policy.
    hasher.update(SERVICE_WORKER_TEMPLATE.as_bytes());

    for (asset, path) in asset_entries {
        hasher.update(asset.as_bytes());
        hasher.update([0]);

        if let Ok(bytes) = fs::read(path) {
            hasher.update(bytes);
        }

        hasher.update([0xff]);
    }

    URL_SAFE_NO_PAD.encode(&hasher.finalize()[..12])
}

fn path_to_uri(site_root: &str, path: &str) -> String {
    let relative_path = path.strip_prefix(site_root).unwrap_or(path);
    if relative_path.starts_with("/pkg/") {
        relative_path.to_string()
    } else {
        format!("/assets{relative_path}")
    }
}

#[cfg(test)]
mod tests {
    use leptos::prelude::LeptosOptions;
    use std::fs;
    use uuid::Uuid;

    use super::{
        gameplay_wasm,
        render_worker_script,
        PwaDocumentAssets,
        PwaManifest,
        CACHE_FIRST_PLACEHOLDER,
        CACHE_NAME_PLACEHOLDER,
        GAMEPLAY_WASM_PLACEHOLDER,
        PACKAGE_PRECACHE_PLACEHOLDER,
    };

    #[test]
    fn precache_manifest_contains_only_canonical_package_assets() {
        let root = std::env::temp_dir().join(format!("hive-pwa-{}", Uuid::new_v4()));
        fs::create_dir_all(root.join("pkg/snippets")).unwrap();
        for file in [
            "HiveGame.js",
            "HiveGame.css",
            "HiveGame.wasm",
            "HiveGame.wasm.br",
            "HiveGame.wasm.gz",
            "HiveGame.d.ts",
            "HiveGame_bg.wasm.d.ts",
            "HiveGame.js.map",
            "snippets/helper.js",
        ] {
            fs::write(root.join("pkg").join(file), b"fixture").unwrap();
        }
        for file in ["tile.svg", "tile.svg.br", "tile.svg.gz"] {
            fs::write(root.join(file), b"fixture").unwrap();
        }
        let options = LeptosOptions::builder()
            .output_name("HiveGame")
            .site_root(root.to_str().unwrap())
            .hash_files(true)
            .build();
        let manifest = PwaManifest::from_options(&options);
        fs::remove_dir_all(root).unwrap();

        assert_eq!(
            manifest.assets(),
            [
                "/assets/tile.svg",
                "/pkg/HiveGame.css",
                "/pkg/HiveGame.js",
                "/pkg/HiveGame.wasm",
                "/pkg/snippets/helper.js",
            ]
        );
    }

    #[test]
    fn document_assets_are_versioned_from_cache_version() {
        let assets = PwaDocumentAssets::from_cache_version("abc123");

        assert_eq!(
            assets.apple_touch_icon_href,
            "/assets/android-chrome-192x192.png?v=abc123"
        );
        assert_eq!(assets.pwa_script_src, "/assets/js/pwa.js?v=abc123");
    }

    #[test]
    fn render_worker_script_injects_cache_name_and_assets() {
        let assets = [
            "/pkg/HiveGame.js",
            "/assets/site.webmanifest",
            "/pkg/HiveGame.HASH.wasm",
            "/pkg/__wasm_split.HASH.js",
            "/pkg/split_render_game_123.HASH.wasm",
            "/pkg/split_render_content_456.HASH.wasm",
            "/pkg/chunk_0.HASH.wasm",
            "/pkg/chunk_1.HASH.wasm",
        ]
        .map(str::to_string);
        let gameplay = gameplay_wasm(
            r#"{
                "render_game_123": ["chunk_0.HASH", "split_render_game_123.HASH"],
                "render_content_456": ["chunk_1.HASH", "split_render_content_456.HASH"]
            }"#,
            &assets,
        )
        .unwrap();
        let script = render_worker_script("abc123", &assets, &gameplay, true);

        assert!(script.contains(r#"const CACHE_NAME = "hivegame-cache-abc123";"#));
        assert!(script.contains(
            r#"const PACKAGE_PRECACHE = ["/pkg/HiveGame.js","/pkg/HiveGame.HASH.wasm","/pkg/__wasm_split.HASH.js"];"#
        ));
        assert!(script.contains(
            r#"const GAMEPLAY_WASM = ["/pkg/chunk_0.HASH.wasm","/pkg/split_render_game_123.HASH.wasm"];"#
        ));
        assert!(!script.contains(CACHE_NAME_PLACEHOLDER));
        assert!(!script.contains(PACKAGE_PRECACHE_PLACEHOLDER));
        assert!(!script.contains(GAMEPLAY_WASM_PLACEHOLDER));
        assert!(!script.contains(CACHE_FIRST_PLACEHOLDER));
    }

    #[test]
    fn render_worker_script_json_escapes_cache_name() {
        let script = render_worker_script("quote\"slash\\", &[], &[], true);

        assert!(script.contains(r#"const CACHE_NAME = "hivegame-cache-quote\"slash\\";"#));
        assert!(script.contains("const PACKAGE_PRECACHE = [];"));
    }

    #[test]
    fn only_hashed_file_names_are_served_cache_first() {
        assert!(
            render_worker_script("abc123", &[], &[], true).contains("const CACHE_FIRST = true;")
        );
        assert!(
            render_worker_script("abc123", &[], &[], false).contains("const CACHE_FIRST = false;")
        );
    }
}
