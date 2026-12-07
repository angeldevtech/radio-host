use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use radio_core::model::{Coverage, LibraryManifest, LibraryTrack};
use radio_core::track_key::track_key;
use serde_json::Value;
use tempfile::tempdir;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

fn radio() -> Command {
    Command::new(env!("CARGO_BIN_EXE_radio"))
}

#[test]
fn packages_verified_clips_and_scopes_by_station_and_playlist() {
    use radio_core::model::{Catalog, Placement};
    use radio_core::render_cache::RenderCacheIndex;
    use radio_core::track_key::provisional_key;

    let scratch = tempdir().unwrap();
    let cache = scratch.path().join("cache");
    let library = scratch.path().join("library");
    let bundle = scratch.path().join("bundle");
    fs::create_dir(&cache).unwrap();
    fs::create_dir(&library).unwrap();
    let source = fixture("render-cache");
    let index_bytes = fs::read(source.join("index.json")).unwrap();
    let index: RenderCacheIndex = serde_json::from_slice(&index_bytes).unwrap();
    assert!(index["seg_00000000000000000000000001"].draft);
    assert!(!index["seg_00000000000000000000000010"].draft);
    fs::write(cache.join("index.json"), index_bytes).unwrap();
    for entry in index.values() {
        let payload =
            fs::read_to_string(source.join(entry.clip_path.with_extension("txt"))).unwrap();
        fs::write(cache.join(&entry.clip_path), payload.trim()).unwrap();
    }

    let mut track = manifest_track("Example Song", &["en"], &[]);
    track.youtube_id = Some("dQw4w9WgXcQ".into());
    track.filename_title = Some("Example Artist - Example Song".into());
    track.playlists = vec!["Playlist 001".into()];
    let key = track.track_key.clone();
    let file_alias = provisional_key(
        None,
        track.filename_title.as_deref().unwrap(),
        track.duration_ms,
    );
    write_manifest(&library, "demo", vec![track]);

    let package = |filters: &[&str], code| {
        report(
            radio()
                .current_dir(scratch.path())
                .args(["package", "--json", "--out"])
                .arg(&bundle)
                .arg("--content")
                .arg(fixture("valid"))
                .arg("--cache")
                .arg(&cache)
                .args(filters)
                .output()
                .unwrap(),
            code,
        )
    };
    let catalog_path = bundle.join("catalog.json");
    let result = package(&["--tracks-from", "library/demo.json"], 0);
    assert_eq!(result["segments"], 2);
    assert_eq!(result["clips"], 2);
    assert!(
        result["missing_clips"]
            .as_array()
            .is_some_and(|ids| !ids.is_empty())
    );
    let catalog: Catalog = serde_json::from_slice(&fs::read(&catalog_path).unwrap()).unwrap();
    assert_eq!(catalog.schema_version, 1);
    assert_eq!(catalog.aliases["yt-v1:dQw4w9WgXcQ"], key);
    assert_eq!(catalog.aliases[&file_alias], key);
    assert_eq!(
        catalog.aliases["yt-v1:cR2XilcGYOo"],
        track_key(&["Skrillex", "Sirah"], "Bangarang")
    );
    assert_eq!(catalog.stations[0].name, "Overdrive FM");
    assert_eq!(catalog.stations[0].slogans, ["Keep it in Overdrive."]);
    let host = catalog
        .personas
        .iter()
        .find(|host| host.id == "en_h1")
        .unwrap();
    assert_eq!(host.alias.as_deref(), Some("Mr. Smooth"));
    assert_eq!(catalog.stations[0].talk_every_songs, [3, 5]);
    assert_eq!(catalog.stations[0].station_id_every_min, 20);
    assert_eq!(catalog.segments[0].placement, Placement::Before);
    assert!(catalog.segments[0].talk_over);
    assert!(!catalog.segments[0].draft);
    assert_eq!(catalog.segments[1].placement, Placement::Any);
    assert!(!catalog.segments[1].talk_over);
    for clip in &catalog.segments {
        let entry = &index[&clip.id];
        assert_eq!(clip.clip, format!("sha256:{}", entry.sha256));
        assert_eq!(clip.duration_ms, entry.duration_ms);
        assert_eq!(
            fs::read(bundle.join("clips").join(format!("{}.ogg", entry.sha256))).unwrap(),
            fs::read(cache.join(&entry.clip_path)).unwrap(),
        );
    }

    let explicit_playlist = [
        "--tracks-from",
        "library/demo.json",
        "--playlist",
        "Playlist 001",
        "--station",
        "en",
    ];
    assert_eq!(package(&explicit_playlist, 0)["segments"], 1);
    let filters = ["--tracks-from", "Playlists/Playlist 001", "--station", "en"];
    assert_eq!(package(&filters, 0)["segments"], 1);
    let previous = fs::read(&catalog_path).unwrap();
    let catalog: Catalog = serde_json::from_slice(&previous).unwrap();
    assert_eq!(catalog.stations.len(), 1);
    assert_eq!(catalog.stations[0].id, "en");
    assert_eq!(catalog.personas.len(), 3);
    assert!(
        catalog
            .personas
            .iter()
            .all(|persona| persona.station == "en")
    );

    fs::write(cache.join("intro.ogg"), "broken").unwrap();
    assert_eq!(package(&filters, 2)["ok"], false);
    assert_eq!(fs::read(&catalog_path).unwrap(), previous);

    fs::remove_file(cache.join("intro.ogg")).unwrap();
    let result = package(&filters, 0);
    assert_eq!(result["segments"], 0);
    assert!(
        result["missing_clips"]
            .as_array()
            .unwrap()
            .contains(&Value::from("seg_00000000000000000000000001"))
    );
}

fn report(output: Output, expected: i32) -> Value {
    assert_eq!(
        output.status.code(),
        Some(expected),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn approves_filtered_drafts_and_preserves_other_content_bytes() {
    const APPROVED: &str = r#""status": "approved""#;
    const DRAFT: &str = r#""status": "draft""#;
    const LOW_ID: &str = "seg_00000000000000000000000106";
    const INTRO_ID: &str = "seg_00000000000000000000000001";
    const NEWS_ID: &str = "seg_00000000000000000000000108";

    let scratch = tempdir().unwrap();
    let content = scratch.path().join("content");
    let valid = fixture("valid");
    for entry in walkdir::WalkDir::new(&valid) {
        let entry = entry.unwrap();
        let destination = content.join(entry.path().strip_prefix(&valid).unwrap());
        if entry.file_type().is_dir() {
            fs::create_dir_all(destination).unwrap();
        } else {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
    let song = content
        .join("songs/c1/c17a08a63494576891606c2a7acb83da2dd2d9b9ee5c8a075444ad80d4bb05e8.json");
    let generic = content.join("generic/es/bit.json");
    let news = content.join("news/es/2026/11/20261129.json");
    let song_original = fs::read_to_string(&song).unwrap();
    // Exercise untouched CRLF, whitespace, and preexisting approved segments.
    let song_original = format!(
        " \r\n{}",
        song_original.replace("\r\n", "\n").replace('\n', "\r\n")
    );
    let song_draft = song_original.replacen(APPROVED, DRAFT, 1);
    let low_draft = fs::read_to_string(&generic)
        .unwrap()
        .replace(APPROVED, DRAFT)
        .replace(r#""confidence": "high""#, r#""confidence": "low""#);
    let news_original = fs::read_to_string(&news).unwrap();
    let news_draft = news_original.replace(APPROVED, DRAFT);
    for (file, bytes) in [
        (&song, &song_draft),
        (&generic, &low_draft),
        (&news, &news_draft),
    ] {
        fs::write(file, bytes).unwrap();
    }
    let approve = |args: &[&str], code| {
        report(
            radio()
                .args(["approve", "--json", "--content"])
                .arg(&content)
                .args(args)
                .output()
                .unwrap(),
            code,
        )
    };
    let exclude = scratch.path().join("exclude.txt");
    fs::write(&exclude, "").unwrap();
    approve(&[], 2);
    approve(&["--exclude-ids-file", exclude.to_str().unwrap()], 2);
    let preview = approve(&["--all", "--dry-run"], 0);
    assert_eq!(preview["approved"], 2);
    assert_eq!(
        preview["by_scope"],
        serde_json::json!({"songs": 1, "news": 1})
    );
    assert_eq!(preview["by_station"], serde_json::json!({"en": 1, "es": 1}));
    assert_eq!(
        preview["by_kind"],
        serde_json::json!({"intro": 1, "news": 1})
    );
    assert_eq!(preview["skipped_ids"], serde_json::json!([LOW_ID]));
    assert_eq!(fs::read_to_string(&song).unwrap(), song_draft);
    assert_eq!(fs::read_to_string(&news).unwrap(), news_draft);

    let include = scratch.path().join("include.txt");
    fs::write(&include, format!(" {INTRO_ID} \r\n{NEWS_ID}\r\n")).unwrap();
    fs::write(&exclude, format!("{NEWS_ID}\n")).unwrap();
    let applied = approve(
        &[
            "--ids-file",
            include.to_str().unwrap(),
            "--exclude-ids-file",
            exclude.to_str().unwrap(),
        ],
        0,
    );
    assert_eq!(applied["approved"], 1);
    assert_eq!(fs::read_to_string(&song).unwrap(), song_original);
    assert_eq!(fs::read_to_string(&news).unwrap(), news_draft);
    let generic_only = approve(&["--scope", "generic"], 0);
    assert_eq!(generic_only["approved"], 0);
    assert_eq!(generic_only["skipped_ids"], serde_json::json!([LOW_ID]));
    assert_eq!(fs::read_to_string(&news).unwrap(), news_draft);
    assert_eq!(
        approve(&["--kind", "news", "--created-by", "fix"], 0)["approved"],
        1
    );
    assert_eq!(fs::read_to_string(&news).unwrap(), news_original);
    assert_eq!(fs::read_to_string(&generic).unwrap(), low_draft);
    assert_eq!(approve(&["--all"], 0)["approved"], 0);
    report(
        radio()
            .args(["validate", "--json"])
            .arg(&content)
            .output()
            .unwrap(),
        0,
    );
}

#[test]
fn imports_and_packages_dialogue_and_flags_fact_changes() {
    let scratch = tempdir().unwrap();
    let content = scratch.path().join("content");
    let valid = fixture("valid");
    for entry in walkdir::WalkDir::new(&valid) {
        let entry = entry.unwrap();
        let destination = content.join(entry.path().strip_prefix(&valid).unwrap());
        if entry.file_type().is_dir() {
            fs::create_dir_all(destination).unwrap();
        } else {
            fs::copy(entry.path(), destination).unwrap();
        }
    }

    let track = track_key(&["Example Artist"], "Example Song");
    let input = scratch.path().join("draft.json");
    let mut script = serde_json::json!({
        "kind": "dialogue",
        "turns": [
            {"persona": "en_h1", "text": "They used brushes for that snare."},
            {"persona": "en_h2", "text": "That's how the drummer gets the dust out."}
        ],
        "placement": "outro",
        "uses_facts": [
            {"segment_id":"seg_00000000000000000000000003","fact":1,"checked_at":"2026-11-29"}
        ],
        "status": "approved"
    });
    let import = |script: &Value, code| {
        fs::write(&input, serde_json::to_vec(script).unwrap()).unwrap();
        report(
            radio()
                .arg("import-script")
                .arg(&input)
                .arg("--content")
                .arg(&content)
                .args(["--station", "en", "--track", &track, "--json"])
                .output()
                .unwrap(),
            code,
        )
    };
    let imported = import(&script, 0);
    let id = imported["ids"][0].as_str().unwrap();
    let path = Path::new(imported["path"].as_str().unwrap());
    let saved = fs::read(path).unwrap();
    let mut song: Value = serde_json::from_slice(&saved).unwrap();
    let dialogue = song["segments"].as_array().unwrap().last().unwrap();
    assert_eq!(dialogue["id"], id);
    assert_eq!(dialogue["status"], "draft");
    assert_eq!(dialogue["targets"]["tracks"][0], track);

    let cache = scratch.path().join("cache");
    fs::create_dir(&cache).unwrap();
    let fixtures = fixture("render-cache");
    let index: Value =
        serde_json::from_slice(&fs::read(fixtures.join("index.json")).unwrap()).unwrap();
    let clip = &index["seg_00000000000000000000000001"];
    let file = Path::new(clip["clip_path"].as_str().unwrap());
    let audio = fs::read_to_string(fixtures.join(file.with_extension("txt"))).unwrap();
    fs::write(cache.join(file), audio.trim()).unwrap();
    let new_index = serde_json::json!({id: clip});
    fs::write(
        cache.join("index.json"),
        serde_json::to_vec(&new_index).unwrap(),
    )
    .unwrap();
    let bundle = scratch.path().join("bundle");
    let packaged = report(
        radio()
            .current_dir(scratch.path())
            .args(["package", "--include-drafts", "--json", "--out"])
            .arg(&bundle)
            .arg("--content")
            .arg(&content)
            .arg("--cache")
            .arg(&cache)
            .output()
            .unwrap(),
        0,
    );
    assert_eq!(packaged["segments"], 1);
    let catalog: Value =
        serde_json::from_slice(&fs::read(bundle.join("catalog.json")).unwrap()).unwrap();
    assert_eq!(catalog["segments"][0]["id"], id);
    assert_eq!(catalog["segments"][0]["placement"], "after");
    assert_eq!(catalog["segments"][0]["talk_over"], false);

    script["placement"] = "sideways".into();
    assert_eq!(
        import(&script, 1)["diagnostics"][0]["code"],
        "invalid_script"
    );
    assert_eq!(fs::read(path).unwrap(), saved);

    let validate = |song: &Value, expected| {
        fs::write(path, serde_json::to_vec(song).unwrap()).unwrap();
        let result = report(
            radio()
                .args(["validate", "--json"])
                .arg(&content)
                .output()
                .unwrap(),
            1,
        );
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| { item["segment_id"] == id && item["code"] == expected })
        );
    };
    song["segments"][2]["facts"][0]["checked_at"] = "2026-12-01".into();
    validate(&song, "refreshed_fact_reference");
    song["segments"][2]["status"] = "rejected".into();
    validate(&song, "invalid_fact_reference");
}

#[test]
fn imports_plain_text_into_generic_content_and_creates_song_files() {
    let scratch = tempdir().unwrap();
    let root = scratch.path().join("content");
    fs::create_dir_all(root.join("station/en")).unwrap();
    fs::create_dir(root.join("personas")).unwrap();
    fs::copy(
        fixture("valid/station/en/station.json"),
        root.join("station/en/station.json"),
    )
    .unwrap();
    for host in ["en_h1", "en_h2", "en_h3"] {
        let path = format!("personas/{host}.json");
        fs::copy(fixture("valid").join(&path), root.join(path)).unwrap();
    }
    let input = scratch.path().join("host.txt");
    let import = |args: &[&str]| {
        let result = report(
            radio()
                .arg("import-script")
                .arg(&input)
                .arg("--content")
                .arg(&root)
                .args(["--station", "en", "--json"])
                .args(args)
                .output()
                .unwrap(),
            0,
        );
        let path = PathBuf::from(result["path"].as_str().unwrap());
        let parsed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        (path, parsed)
    };

    fs::write(&input, "Back for another round.").unwrap();
    let (path, generic) = import(&[
        "--kind",
        "generic",
        "--slot",
        "back_to_music",
        "--persona",
        "en_h1",
    ]);
    assert!(path.parent().unwrap().ends_with("generic/en"));
    assert_eq!(generic[0]["text"], "Back for another round.");
    assert_eq!(generic[0]["targets"]["slot"], "back_to_music");

    fs::write(&input, "en_h1: Cue the record.\nen_h2: Gladly.").unwrap();
    let (path, song) = import(&[
        "--kind",
        "dialogue",
        "--placement",
        "intro",
        "--artist",
        "Example Artist",
        "--title",
        "New Song",
    ]);
    let track = track_key(&["Example Artist"], "New Song");
    let digest = track.strip_prefix("meta-v1:").unwrap();
    assert!(path.ends_with(format!("songs/{}/{digest}.json", &digest[..2])));
    assert_eq!(song["track"]["key"], track);
    assert_eq!(song["segments"][0]["placement"], "intro");
    assert_eq!(song["segments"][0]["turns"][1]["persona"], "en_h2");
}

#[test]
fn imports_header_scripts_across_tracks_using_numbered_facts() {
    let scratch = tempdir().unwrap();
    let content = scratch.path().join("content");
    let valid = fixture("valid");
    for entry in walkdir::WalkDir::new(&valid) {
        let entry = entry.unwrap();
        let destination = content.join(entry.path().strip_prefix(&valid).unwrap());
        if entry.file_type().is_dir() {
            fs::create_dir_all(destination).unwrap();
        } else {
            fs::copy(entry.path(), destination).unwrap();
        }
    }
    let first = track_key(&["Example Artist"], "Example Song");
    let second = track_key(&["Example Artist"], "Second Song");
    let queue = scratch.path().join("queue.json");
    fs::write(
        &queue,
        serde_json::to_vec(&serde_json::json!({
            "tracks": [{
                "track_key": first, "artists": ["Example Artist"], "title": "Example Song",
                "batch": "01", "sensitive": true, "notes": "Focus on the recording."
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    let command = || {
        let mut cmd = radio();
        cmd.current_dir(scratch.path());
        cmd
    };
    let facts = report(
        command()
            .args([
                "facts",
                "--track",
                "éxample song",
                "--station",
                "en",
                "--json",
                "--content",
            ])
            .arg(&content)
            .arg("--queue")
            .arg(&queue)
            .output()
            .unwrap(),
        0,
    );
    let reference = &facts["stations"]["en"][0]["reference"];
    assert_eq!(facts["stations"]["en"][0]["number"], 1);
    assert_eq!(facts["track"]["sensitive"], true);
    assert_eq!(facts["track"]["notes"], "Focus on the recording.");
    assert_eq!(reference["segment_id"], "seg_00000000000000000000000002");

    let input = scratch.path().join("scripts.txt");
    fs::write(&input, "The next record is Second Song.").unwrap();
    report(
        command()
            .arg("import-script")
            .arg(&input)
            .args([
                "--station",
                "en",
                "--artist",
                "Example Artist",
                "--title",
                "Second Song",
                "--kind",
                "intro",
                "--persona",
                "en_h1",
                "--json",
                "--content",
            ])
            .arg(&content)
            .output()
            .unwrap(),
        0,
    );
    let import = |scripts: &str, code| {
        fs::write(&input, scripts).unwrap();
        report(
            command()
                .arg("import-script")
                .arg(&input)
                .args(["--json", "--content"])
                .arg(&content)
                .arg("--queue")
                .arg(&queue)
                .output()
                .unwrap(),
            code,
        )
    };
    let scripts = format!(
        "---
queue: 1
station: en
kind: dialogue
placement: outro
payoff: deadpan
uses_facts: 1
hosts: h1, h2
h1: They used brushes for that snare.
h2: That's how the drummer gets the dust out.
---
track: {second}
station: en
kind: dialogue
placement: intro
payoff: sincere
hosts: h3, h1
h3: [pause] I'm looking forward to the quiet part.
h1: Let it breathe.
"
    );
    let song_paths: Vec<_> = [&first, &second]
        .into_iter()
        .map(|key| {
            let digest = key.strip_prefix("meta-v1:").unwrap();
            content
                .join("songs")
                .join(&digest[..2])
                .join(format!("{digest}.json"))
        })
        .collect();
    let before: Vec<_> = song_paths
        .iter()
        .map(|path| fs::read(path).unwrap())
        .collect();
    let invalid = scripts
        .replace("Let it breathe.", "FÁM, let it breathe.")
        .replace("payoff: sincere", "payoff: surprise");
    let failure = import(&invalid, 1);
    let codes: Vec<_> = failure["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["severity"] == "error")
        .map(|diagnostic| diagnostic["code"].as_str().unwrap())
        .collect();
    assert_eq!(codes, ["unknown_payoff", "vetoed_phrase"]);
    for (path, bytes) in song_paths.iter().zip(before) {
        assert_eq!(fs::read(path).unwrap(), bytes);
    }
    let imported = import(&scripts, 0);
    assert_eq!(imported["ids"].as_array().unwrap().len(), 2);
    assert_eq!(imported["paths"].as_array().unwrap().len(), 2);
    let song: Value = serde_json::from_slice(&fs::read(&song_paths[0]).unwrap()).unwrap();
    let saved = song["segments"].as_array().unwrap().last().unwrap();
    assert_eq!(&saved["uses_facts"][0], reference);
    assert_eq!(saved["turns"][1]["persona"], "en_h2");
    assert_eq!(saved["tags"][0], "payoff:deadpan");

    let dialogue_report = |args: &[&str]| {
        report(
            command()
                .args(["dialogue-report", "--json", "--content"])
                .arg(&content)
                .arg("--queue")
                .arg(&queue)
                .args(args)
                .output()
                .unwrap(),
            1,
        )
    };
    let batch = dialogue_report(&["--batch", "01"]);
    assert_eq!(batch["tracks"][0]["sensitive"], true);
    assert_eq!(batch["tracks"][0]["notes"], "Focus on the recording.");
    assert_eq!(batch["stations"]["en"]["tracks"][&first], 1);
    let both = dialogue_report(&["--tracks", &first, &second, &first]);
    let station = &both["stations"]["en"];
    assert_eq!(station["dialogues"], 2);
    assert_eq!(station["placement"]["intro"]["count"], 1);
    assert_eq!(station["pairs"]["en_h1+en_h3"]["percent"], 50.0);
    assert_eq!(station["closers"]["en_h2"]["count"], 1);
    assert_eq!(station["payoffs"]["sincere"]["count"], 1);
    assert_eq!(station["pause"]["count"], 1);
    assert_eq!(station["closer_pause"]["count"], 0);
    assert!(
        station["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| { item["metric"] == "pair:en_h2+en_h3" && item["minimum"] == true })
    );
    assert!(
        station["violations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| { item["metric"] == "pause" && item["limit_percent"] == 33 })
    );
}

#[test]
fn validates_the_content_fixtures() {
    let result = report(
        radio()
            .arg("validate")
            .arg(fixture("valid"))
            .arg("--json")
            .output()
            .unwrap(),
        0,
    );
    assert_eq!(result["ok"], true);
    assert_eq!(result["diagnostics"], serde_json::json!([]));

    let result = report(
        radio()
            .arg("validate")
            .arg(fixture("invalid"))
            .arg("--json")
            .output()
            .unwrap(),
        1,
    );
    assert_eq!(result["ok"], false);
    let diagnostics = result["diagnostics"].as_array().unwrap();
    for code in [
        "invalid_schema",
        "duplicate_id",
        "duplicate_text",
        "unknown_persona",
        "persona_station_mismatch",
        "language_mismatch",
        "unknown_station",
        "invalid_delivery_tag",
        "too_many_delivery_tags",
        "text_too_long",
        "markup_in_text",
        "invalid_id",
        "invalid_supersedes",
        "invalid_created_at",
        "invalid_dialogue",
        "invalid_expiry",
        "invalid_max_plays",
        "missing_facts",
        "invalid_sources",
        "invalid_checked_at",
        "fact_not_volatile",
        "duplicate_claim",
        "song_target",
        "invalid_targets",
        "identity_key",
        "invalid_energy",
        "baseline_config",
    ] {
        assert!(
            diagnostics
                .iter()
                .any(|item| item["code"] == code && item["severity"] == "error"),
            "missing {code} in {diagnostics:?}"
        );
    }
    assert_eq!(
        diagnostics
            .iter()
            .filter(|item| item["code"] == "invalid_schema" && item["segment_id"].is_string())
            .count(),
        4
    );
    for id in [
        "seg_00000000000000000000009001",
        "seg_00000000000000000000009002",
    ] {
        assert!(
            diagnostics
                .iter()
                .any(|item| { item["segment_id"] == id && item["code"] == "invalid_schema" })
        );
    }
    assert!(
        diagnostics
            .iter()
            .any(|item| item["code"] == "track_coverage" && item["severity"] == "warning")
    );
}

#[test]
fn baseline_cli_plans_for_a_new_station_and_audits_redundancy() {
    let scratch = tempdir().unwrap();
    let root = scratch.path();
    let paths = [
        "station/fr/station.json",
        "station/fr/baseline.json",
        "station/baseline-topics.json",
        "personas/camille.json",
        "personas/luc.json",
        "personas/max.json",
    ];
    for path in paths {
        let dest = root.join(path);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(fixture("valid").join(path), dest).unwrap();
    }
    let run = |command, args: &[&str], code| {
        report(
            radio()
                .args([
                    "baseline",
                    command,
                    "--station",
                    "fr",
                    "--json",
                    "--content",
                ])
                .arg(root)
                .args(args)
                .output()
                .unwrap(),
            code,
        )
    };
    let before = run("status", &[], 0);
    assert_eq!(before["pools"]["bit"]["missing"], 1);
    assert_eq!(before["topics"]["everyday"]["missing"], 2);

    let chunk = run("next", &["--size", "60"], 0);
    assert_eq!(run("next", &["--size", "60"], 0), chunk);
    assert_eq!(chunk["lang"], "fr-FR");
    assert_eq!(chunk["hosts"], serde_json::json!(["camille", "luc", "max"]));
    let items = chunk["items"].as_array().unwrap();
    assert_eq!(items.len(), 4);
    let cue = items.iter().find(|item| item["pool"] == "next_up").unwrap();
    assert_eq!(cue["fits"]["genre_families"], serde_json::json!(["pop"]));
    assert_eq!(cue["fits"]["tempo"], serde_json::json!(["mid"]));
    let bit = items.iter().find(|item| item["pool"] == "bit").unwrap();
    let seed = &bit["topic"]["seed_id"];

    let generic = root.join("generic/fr");
    fs::create_dir_all(&generic).unwrap();
    let make = |number: u32, text, tags: &Value, expires_at: Option<&str>| {
        serde_json::json!({
            "id": format!("seg_{number:026}"), "kind": "bit", "station": "fr", "lang": "fr-FR",
            "persona": "camille", "text": text, "targets": {"tracks": []}, "tags": tags,
            "confidence": "high", "status": "draft", "expires_at": expires_at,
            "created_at": "2026-12-02T14:00:00Z", "created_by": "test"
        })
    };
    let history = generic.join("expired.json");
    fs::write(
        &history,
        serde_json::to_vec(&vec![make(
            1,
            "Un script déjà expiré.",
            &bit["tags"],
            Some("2000-01-01T00:00:00Z"),
        )])
        .unwrap(),
    )
    .unwrap();
    let after_expiry = run("status", &[], 0);
    assert_eq!(after_expiry["pools"]["bit"]["missing"], 1);
    assert_eq!(after_expiry["available_seeds"]["everyday"], 3);
    assert!(
        run("next", &[], 0)["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["topic"]["seed_id"] != *seed)
    );

    let batch = generic.join("batch.json");
    let tags = serde_json::json!([]);
    fs::write(
        &batch,
        serde_json::to_vec(&vec![
            make(
                2,
                "Figure-toi que le carton attend toujours derrière la porte du studio.",
                &tags,
                None,
            ),
            make(
                3,
                "[pause] FIGURE-TOI que le carton attend toujours derrière la porte du studio !",
                &tags,
                None,
            ),
            make(
                4,
                "Figure-toi que le courrier attend toujours derrière la porte du studio.",
                &tags,
                None,
            ),
            make(5, "[pause] Un script déjà expiré.", &tags, None),
        ])
        .unwrap(),
    )
    .unwrap();
    let findings = run("lint", &[], 0);
    assert_eq!(findings["ok"], true);
    let codes = findings["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| finding["code"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        codes,
        [
            "baseline_duplicate_text",
            "baseline_near_duplicate",
            "baseline_repeated_opener",
            "baseline_catchphrase_cap"
        ]
        .into_iter()
        .collect()
    );
    let strict = run("lint", &["--strict"], 1);
    assert_eq!(strict["ok"], false);
    assert!(
        strict["findings"]
            .as_array()
            .unwrap()
            .iter()
            .all(|finding| finding["severity"] == "error")
    );

    fs::write(
        &batch,
        serde_json::to_vec(&vec![make(6, "Un nouveau script.", &bit["tags"], None)]).unwrap(),
    )
    .unwrap();
    let conflict = run("status", &[], 1);
    assert!(
        conflict["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["code"] == "baseline_duplicate_seed")
    );
}

#[test]
fn reports_environment_errors_and_generates_ulids() {
    let scratch = tempdir().unwrap();
    let result = report(
        radio()
            .arg("validate")
            .arg(scratch.path().join("missing"))
            .arg("--json")
            .output()
            .unwrap(),
        2,
    );
    assert_eq!(result["ok"], false);
    let result = report(radio().args(["new-id", "--json"]).output().unwrap(), 0);
    let id = result["id"].as_str().unwrap();
    assert!(ulid::Ulid::from_string(id.strip_prefix("seg_").unwrap()).is_ok());
}

#[test]
fn ingest_writes_a_stable_union_with_counts_and_missing_tracks() {
    let scratch = tempdir().unwrap();
    let library = scratch.path().join("library");
    let content = scratch.path().join("content");
    fs::create_dir(&library).unwrap();
    for entry in walkdir::WalkDir::new(fixture("valid")).min_depth(1) {
        let entry = entry.unwrap();
        let target = content.join(entry.path().strip_prefix(fixture("valid")).unwrap());
        if entry.file_type().is_dir() {
            fs::create_dir_all(target).unwrap();
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
    let en_file = content.join("station/en/station.json");
    let mut en: Value = serde_json::from_slice(&fs::read(&en_file).unwrap()).unwrap();
    en["eligibility"]["track_languages"] = serde_json::json!(["en"]);
    fs::write(en_file, serde_json::to_vec(&en).unwrap()).unwrap();

    let mut covered = manifest_track("Example Song", &["es"], &["Pop"]);
    let other = manifest_track("Another Song", &["es"], &[]);
    write_manifest(&library, "dev_a", vec![covered.clone(), other]);
    covered.languages = vec!["en-US".into()];
    covered.genres = vec!["Jazz".into()];
    write_manifest(&library, "dev_b", vec![covered]);
    let ingest = || {
        report(
            radio()
                .arg("ingest")
                .arg("--library")
                .arg(&library)
                .arg("--content")
                .arg(&content)
                .arg("--json")
                .output()
                .unwrap(),
            0,
        )
    };
    assert_eq!(ingest()["coverage"]["tracks"], 2);

    let path = content.join("coverage.json");
    let bytes = fs::read(&path).unwrap();
    let coverage: Coverage = serde_json::from_slice(&bytes).unwrap();
    let [uncovered, covered] = coverage.tracks.as_slice() else {
        panic!("expected exactly two tracks")
    };
    assert_eq!(uncovered.track.title, "Another Song");
    assert_eq!(uncovered.stations["es"].missing, 4);
    assert!(!uncovered.stations.contains_key("en"));
    assert_eq!(covered.track.title, "Example Song");
    assert_eq!(covered.stations["es"].outro, 1);
    assert_eq!(covered.stations["es"].trivia, 2);
    assert_eq!(covered.stations["en"].intro, 1);
    assert_eq!(covered.stations["en"].release_trivia, 1);
    assert_eq!(covered.stations["en"].distinct_facts, 2);
    assert_eq!(covered.stations["en"].missing, 0);
    assert_eq!(covered.genres, ["Jazz", "Pop"]);
    assert_eq!(covered.languages, ["en-US", "es"]);
    ingest();
    assert_eq!(bytes, fs::read(path).unwrap());
}

fn manifest_track(title: &str, languages: &[&str], genres: &[&str]) -> LibraryTrack {
    let artists = vec!["Example Artist".to_owned()];
    LibraryTrack {
        local_track_id: 1,
        track_key: track_key(&artists, title),
        key_metadata: None,
        title: title.to_owned(),
        artists,
        album: None,
        year: None,
        genres: genres.iter().map(ToString::to_string).collect(),
        languages: languages.iter().map(ToString::to_string).collect(),
        version: None,
        duration_ms: 1000,
        recording_mbid: None,
        energy: None,
        moods: Vec::new(),
        bpm: None,
        vocal_type: None,
        explicit: None,
        metadata_source: Default::default(),
        youtube_id: None,
        filename_title: None,
        filename_artist_hint: None,
        playlists: Vec::new(),
        needs_identity: false,
    }
}

fn write_manifest(library: &Path, id: &str, tracks: Vec<LibraryTrack>) {
    let manifest = LibraryManifest {
        schema_version: 1,
        library_id: id.to_owned(),
        generated_at: "2026-11-29T10:00:00Z".to_owned(),
        tracks,
    };
    fs::write(
        library.join(format!("{id}.json")),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
}

#[test]
fn warns_about_track_coverage_shortfalls_and_the_soft_maximum() {
    let scratch = tempdir().unwrap();
    let source = fixture("valid");
    for entry in walkdir::WalkDir::new(&source).min_depth(1) {
        let entry = entry.unwrap();
        let path = entry.path().strip_prefix(&source).unwrap();
        let target = scratch.path().join(path);
        if entry.file_type().is_dir() {
            fs::create_dir(&target).unwrap();
        } else if path.starts_with("songs") {
            let mut song: Value = serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
            song["segments"][0]["status"] = "draft".into();
            song["segments"][1]["confidence"] = "low".into();
            let segments = song["segments"].as_array_mut().unwrap();
            let intro = segments[7].clone();
            for index in 200..212 {
                let mut extra = intro.clone();
                extra["id"] = format!("seg_{index:026}").into();
                extra["text"] = format!("Viene Example Song. Versión {index}.").into();
                segments.push(extra);
            }
            fs::write(&target, serde_json::to_vec(&song).unwrap()).unwrap();
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
    let result = report(
        radio()
            .arg("validate")
            .arg(scratch.path())
            .arg("--json")
            .output()
            .unwrap(),
        0,
    );
    let diagnostics = result["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 2);
    assert_eq!(diagnostics[0]["code"], "track_coverage");
    assert_eq!(diagnostics[0]["severity"], "warning");
    assert!(
        diagnostics[0]["message"]
            .as_str()
            .unwrap()
            .contains("needs 2 more playable segments")
    );
    assert_eq!(diagnostics[1]["code"], "track_coverage_max");
    assert_eq!(diagnostics[1]["severity"], "warning");
    assert!(
        diagnostics[1]["message"]
            .as_str()
            .unwrap()
            .contains("has 16 playable segments")
    );
}

#[test]
fn scan_deduplicates_tagged_audio_and_leaves_the_music_tree_read_only() {
    let scratch = tempdir().unwrap();
    let music = scratch.path().join("music");
    fs::create_dir(&music).unwrap();
    fs::create_dir(music.join("playlist")).unwrap();
    let tagged = wave(Some("Song"), Some("Artist"));
    fs::write(music.join("one.wav"), &tagged).unwrap();
    fs::write(music.join("playlist/two.WAV"), &tagged).unwrap();
    fs::write(music.join("invalid.wav"), b"not a WAV").unwrap();
    fs::write(music.join("missing.wav"), wave(Some("Other Song"), None)).unwrap();

    let blocked = music.join("new/manifest.json");
    let scan = |out: &Path, code| {
        report(
            radio()
                .arg("scan")
                .arg(&music)
                .args(["--library-id", "test", "--out"])
                .arg(out)
                .arg("--json")
                .output()
                .unwrap(),
            code,
        )
    };
    assert!(
        scan(&blocked, 2)["error"]
            .as_str()
            .unwrap()
            .contains("outside the music directory")
    );
    assert!(!music.join("new").exists());

    let output = scratch.path().join("out/manifest.json");
    let result = scan(&output, 0);
    assert_eq!(result["audio_files"], 4);
    assert_eq!(result["tracks"], 2);
    assert_eq!(result["duplicates"], 1);
    assert_eq!(result["files_skipped"], 1);
    assert_eq!(result["unreadable_files"], 1);
    assert_eq!(result["missing_artist"], 1);
    assert_eq!(result["missing_title"], 0);
    let manifest: LibraryManifest = serde_json::from_slice(&fs::read(output).unwrap()).unwrap();
    let track = manifest
        .tracks
        .iter()
        .find(|track| !track.needs_identity)
        .unwrap();
    assert_eq!(track.track_key, track_key(&["Artist"], "Song"));
    assert_eq!(track.duration_ms, 100);
    assert_eq!(fs::read(music.join("one.wav")).unwrap(), tagged);
    assert_eq!(fs::read(music.join("playlist/two.WAV")).unwrap(), tagged);
}

#[test]
fn scan_and_ingest_resolve_identity_without_guessing_and_merge_aliases() {
    let scratch = tempdir().unwrap();
    let root = scratch.path();
    let music = root.join("music");
    let mirror = root.join("mirror");
    let library = root.join("library");
    let content = root.join("content");
    for dir in [
        music.join("Playlist 001"),
        music.join("Playlist 002"),
        mirror.join("Playlist 003"),
        content.join("identity"),
    ] {
        fs::create_dir_all(dir).unwrap();
    }
    let blank = wave(None, None);
    for file in [
        "Playlist 001/Guess - Bangarang [cR2XilcGYOo].wav",
        "Playlist 002/Guess - Bangarang [cR2XilcGYOo].wav",
        "Playlist 001/Another [abcDEF12345].wav",
        "Playlist 002/Third [abcDEF23456].wav",
    ] {
        fs::write(music.join(file), &blank).unwrap();
    }
    let tagged = wave(Some("Third"), Some("Artist A; Artist B"));
    fs::write(mirror.join("Playlist 003/Third [abcDEF23456].wav"), &tagged).unwrap();
    fs::write(mirror.join("Playlist 003/Third [abcDEF34567].wav"), &tagged).unwrap();
    fs::write(
        music.join("Playlist 001/Third alternate [abcDEF34567].wav"),
        &blank,
    )
    .unwrap();
    let manifest = library.join("test.json");
    let scan = |out: &Path, code| {
        report(
            radio()
                .arg("scan")
                .arg(&music)
                .arg(&mirror)
                .args(["--library-id", "test", "--out"])
                .arg(out)
                .arg("--json")
                .output()
                .unwrap(),
            code,
        )
    };
    let blocked = mirror.join("new/manifest.json");
    scan(&blocked, 2);
    assert!(!mirror.join("new").exists());
    let stats = scan(&manifest, 0);
    assert_eq!(stats["tracks"], 3);
    assert_eq!(stats["from_tags"], 1);
    assert_eq!(stats["duplicates"], 4);
    let scanned: LibraryManifest = serde_json::from_slice(&fs::read(&manifest).unwrap()).unwrap();
    let tagged = scanned
        .tracks
        .iter()
        .find(|track| !track.needs_identity)
        .unwrap();
    assert_eq!(tagged.artists, ["Artist A", "Artist B"]);
    assert_eq!(
        tagged.playlists,
        ["Playlist 001", "Playlist 002", "Playlist 003"]
    );
    let unresolved = scanned
        .tracks
        .iter()
        .find(|track| track.playlists.len() == 2)
        .unwrap();
    assert!(unresolved.artists.is_empty());
    assert_eq!(unresolved.title, "Guess - Bangarang");

    let run = |command: &str, args: &[&str]| {
        report(
            radio()
                .arg(command)
                .arg("--library")
                .arg(&library)
                .arg("--content")
                .arg(&content)
                .arg("--json")
                .args(args)
                .output()
                .unwrap(),
            0,
        )
    };
    let queue = run("identify-queue", &["--limit", "1"]);
    assert_eq!(queue.as_array().unwrap().len(), 1);
    assert_eq!(queue[0]["provisional_key"], "yt-v1:cR2XilcGYOo");
    assert_eq!(queue[0]["filename_artist_hint"], "Guess");
    assert!(!content.join("coverage.json").exists());

    let override_path = "identity/yt-v1_cR2XilcGYOo.json";
    let mut identity: Value =
        serde_json::from_slice(&fs::read(fixture("valid").join(override_path)).unwrap()).unwrap();
    identity["confidence"] = "low".into();
    fs::write(
        content.join(override_path),
        serde_json::to_vec(&identity).unwrap(),
    )
    .unwrap();
    assert_eq!(run("identify-queue", &[]).as_array().unwrap().len(), 2);
    fs::copy(
        fixture("valid").join(override_path),
        content.join(override_path),
    )
    .unwrap();
    let original_manifest = fs::read(&manifest).unwrap();
    run("ingest", &[]);
    assert_eq!(original_manifest, fs::read(&manifest).unwrap());
    let coverage: Coverage =
        serde_json::from_slice(&fs::read(content.join("coverage.json")).unwrap()).unwrap();
    let resolved_key = track_key(&["Skrillex", "Sirah"], "Bangarang");
    assert_eq!(coverage.tracks.len(), 2);
    let resolved = coverage
        .tracks
        .iter()
        .find(|track| track.track.key == resolved_key)
        .unwrap();
    assert_eq!(resolved.genres, ["Electronic"]);
    assert_eq!(resolved.energy, Some(5));
    assert_eq!(resolved.moods, ["energetic", "playful"]);
    assert_eq!(coverage.needs_identity.len(), 1);
    assert_eq!(
        coverage.needs_identity[0].provisional_key,
        "yt-v1:abcDEF12345"
    );
    assert_eq!(run("identify-queue", &[]).as_array().unwrap().len(), 1);

    // A copy with complete tags keeps its identity and fills missing fit metadata.
    let mut tagged = manifest_track("Owner Title", &[], &[]);
    tagged.youtube_id = Some("cR2XilcGYOo".into());
    let tagged_key = tagged.track_key.clone();
    let mut other = manifest_track("Bangarang", &[], &[]);
    other.artists = vec!["Skrillex".into(), "Sirah".into()];
    other.track_key = resolved_key;
    other.youtube_id = Some("1Wrs5QeFWbE".into());
    let other_key = other.track_key.clone();
    let mut copy_with_fit_tags = other.clone();
    copy_with_fit_tags.local_track_id = 3;
    copy_with_fit_tags.energy = Some(2);
    copy_with_fit_tags.moods = vec!["calm".into()];
    identity["confidence"] = "medium".into();
    identity["provisional_key"] = "yt-v1:1Wrs5QeFWbE".into();
    fs::write(
        content.join("identity/yt-v1_1Wrs5QeFWbE.json"),
        serde_json::to_vec(&identity).unwrap(),
    )
    .unwrap();
    write_manifest(
        &library,
        "dev_tagged",
        vec![tagged, other, copy_with_fit_tags],
    );
    run("ingest", &[]);
    let coverage: Coverage =
        serde_json::from_slice(&fs::read(content.join("coverage.json")).unwrap()).unwrap();
    assert_eq!(coverage.tracks.len(), 3);
    assert_eq!(coverage.needs_identity.len(), 1);
    let tagged = coverage
        .tracks
        .iter()
        .find(|track| track.track.key == tagged_key)
        .unwrap();
    assert_eq!(tagged.track.title, "Owner Title");
    assert!(tagged.genres.is_empty());
    assert_eq!(tagged.energy, Some(5));
    assert_eq!(tagged.moods, ["energetic", "playful"]);

    let bundle = root.join("bundle");
    report(
        radio()
            .current_dir(root)
            .args(["package", "--json", "--out"])
            .arg(&bundle)
            .output()
            .unwrap(),
        0,
    );
    let catalog: Value =
        serde_json::from_slice(&fs::read(bundle.join("catalog.json")).unwrap()).unwrap();
    assert_eq!(catalog["aliases"]["yt-v1:cR2XilcGYOo"], tagged_key);
    assert_eq!(
        catalog["track_fits"][&tagged_key],
        serde_json::json!({"energy": 5, "moods": ["energetic", "playful"]})
    );
    assert_eq!(
        catalog["track_fits"][&other_key],
        serde_json::json!({"energy": 2, "moods": ["calm"]})
    );
}

#[test]
fn rescan_keeps_established_keys_by_video_id_and_refreshes_scan_metadata() {
    let scratch = tempdir().unwrap();
    let root = scratch.path();
    let music = root.join("new playlist");
    fs::create_dir(&music).unwrap();

    let mut established = manifest_track("Established Title", &[], &[]);
    established.metadata_source = radio_core::model::MetadataSource::Identity;
    established.youtube_id = Some("cR2XilcGYOo".into());
    established.playlists = vec!["old playlist".into()];
    established.energy = Some(5);
    let mut ordinary = manifest_track("Previous Tags", &[], &[]);
    ordinary.youtube_id = Some("1Wrs5QeFWbE".into());
    write_manifest(root, "test", vec![established.clone(), ordinary.clone()]);

    for id in ["cR2XilcGYOo", "1Wrs5QeFWbE"] {
        fs::write(
            music.join(format!("Renamed [{id}].wav")),
            wave(Some(&format!("New Title {id}")), Some("New Artist")),
        )
        .unwrap();
    }
    let output = root.join("test.json");
    for _ in 0..2 {
        let stats = report(
            radio()
                .args(["scan", "--library-id", "test", "--json", "--out"])
                .arg(&output)
                .arg(&music)
                .output()
                .unwrap(),
            0,
        );
        assert_eq!(stats["from_identity"], 1);
        assert_eq!(stats["from_tags"], 1);
        assert_eq!(stats["retained_keys"], 1);
        let scanned: LibraryManifest = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        let pinned = scanned
            .tracks
            .iter()
            .find(|track| track.youtube_id == established.youtube_id)
            .unwrap();
        assert_eq!(pinned.track_key, established.track_key);
        assert_eq!(pinned.artists, established.artists);
        assert_eq!(pinned.title, established.title);
        assert_eq!(pinned.metadata_source, established.metadata_source);
        assert_eq!(pinned.playlists, ["new playlist"]);
        assert_eq!(pinned.energy, None);
        let tagged = scanned
            .tracks
            .iter()
            .find(|track| track.youtube_id == ordinary.youtube_id)
            .unwrap();
        assert_eq!(tagged.track_key, ordinary.track_key);
        assert_eq!(tagged.artists, ["New Artist"]);
        assert_eq!(tagged.title, "New Title 1Wrs5QeFWbE");
        let original = tagged.key_metadata.as_ref().unwrap();
        assert_eq!(original.artists, ordinary.artists);
        assert_eq!(original.title, ordinary.title);
        assert!(radio_core::validate::validate_manifest(&scanned, "test.json").is_empty());
    }
}

fn wave(title: Option<&str>, artist: Option<&str>) -> Vec<u8> {
    fn chunk(id: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut chunk = Vec::from(id.as_slice());
        chunk.extend((data.len() as u32).to_le_bytes());
        chunk.extend(data);
        if !data.len().is_multiple_of(2) {
            chunk.push(0);
        }
        chunk
    }

    let mut wave = b"WAVE".to_vec();
    let mut format = Vec::new();
    format.extend(1_u16.to_le_bytes()); // PCM
    format.extend(1_u16.to_le_bytes()); // Mono
    format.extend(8000_u32.to_le_bytes());
    format.extend(8000_u32.to_le_bytes());
    format.extend(1_u16.to_le_bytes()); // Bytes per sample
    format.extend(8_u16.to_le_bytes());
    wave.extend(chunk(b"fmt ", &format));
    wave.extend(chunk(b"data", &[128; 800]));
    let mut info = b"INFO".to_vec();
    for (id, value) in [(b"INAM", title), (b"IART", artist)] {
        if let Some(value) = value {
            let mut string = value.as_bytes().to_vec();
            string.push(0);
            info.extend(chunk(id, &string));
        }
    }
    wave.extend(chunk(b"LIST", &info));
    chunk(b"RIFF", &wave)
}
