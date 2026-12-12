//! The page host mode's pure `saveAs` rule. It runs natively even though the rest of
//! the crate is wasm32-only.

#[path = "../../src/hostmode.rs"]
mod rules;

use rules::is_save_as;

#[test]
fn save_as_only_when_the_host_gains_a_new_document_file() {
    // Save of the document the host opened, under its own name — and a Save As back to the
    // file the host already has as the document: it stays the document, so `false`.
    assert!(!is_save_as("/projects/Movie.fcproj", Some("/projects/Movie.fcproj"), Some("/projects/Movie.fcproj")));
    // Save As (the session adopts the written path), and the first Save of an untitled
    // project: the file becomes the document's file, new to the host.
    assert!(is_save_as("/projects/Trailer.fcproj", Some("/projects/Movie.fcproj"), Some("/projects/Trailer.fcproj")));
    assert!(is_save_as("/projects/Untitled.fcproj", None, Some("/projects/Untitled.fcproj")));
    // Save a Copy, exports, captions, the schema backup: copies; the document's file stays.
    assert!(!is_save_as("/projects/Movie copy.fcproj", Some("/projects/Movie.fcproj"), Some("/projects/Movie.fcproj")));
    assert!(!is_save_as("/exports/trailer.mp4", Some("/projects/Movie.fcproj"), Some("/projects/Movie.fcproj")));
    assert!(!is_save_as("/exports/captions.srt", None, None));
}

#[test]
fn open_sizes_up_to_the_limit_are_accepted() {
    assert!(open_size_ok(0));
    assert!(open_size_ok(MAX_OPEN_BYTES));
    assert!(!open_size_ok(MAX_OPEN_BYTES + 1));
    assert_eq!(MAX_OPEN_BYTES >> 20, 512);
}

#[test]
fn a_project_over_256_mib_is_refused_before_it_would_be_copied() {
    assert!(project_open_ok(PROJECT_OPEN_MAX));
    assert!(!project_open_ok(PROJECT_OPEN_MAX + 1));
    assert!(open_size_ok(PROJECT_OPEN_MAX + 1), "media may still be that large, as a Blob");
    assert_eq!(PROJECT_OPEN_MAX >> 20, 256);
}

#[test]
fn account_media_locations_accept_only_a_digest_and_a_single_media_name() {
    let digest = "b".repeat(64);
    let path = rules::account_media_location(&digest, "Original cut.mp4").unwrap();
    assert_eq!(rules::account_media_parts(&path), Some((digest.as_str(), "Original cut.mp4")));
    for name in ["", ".", "..", "../outside.mp4", "clip\\next.mp4", "line\n.mp4"] {
        assert!(rules::account_media_location(&digest, name).is_none());
    }
    assert!(rules::account_media_location(&digest.to_uppercase(), "Original cut.mp4").is_none());
    assert!(rules::account_media_parts("/files/Local.mp4").is_none());
    assert!(rules::ACCOUNT_MEDIA_BYTES < rules::MAX_OPEN_BYTES);
}
