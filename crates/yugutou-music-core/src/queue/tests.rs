use super::*;

fn make_track(bvid: &str, cid: u64, title: &str, artist: &str) -> Track {
    Track {
        id: Track::make_id(bvid, cid),
        bvid: bvid.into(),
        aid: cid,
        cid,
        part_index: 1,
        part_title: String::new(),
        raw_title: format!("Raw {title}"),
        title: title.into(),
        artist: artist.into(),
        duration_secs: 180,
        cover: String::new(),
        folder_id: 100,
        page_count: 1,
    }
}

fn sample_tracks() -> Vec<Track> {
    (1..=3)
        .map(|i| {
            make_track(
                &format!("BV{i}"),
                i,
                &format!("Song {i}"),
                &format!("Artist {i}"),
            )
        })
        .collect()
}

#[test]
fn loops_and_steps_back() {
    let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
    assert_eq!(q.current().unwrap().title, "Song 1");
    assert_eq!(q.next(true).unwrap().title, "Song 2");
    assert_eq!(q.next(true).unwrap().title, "Song 3");
    assert_eq!(q.next(true).unwrap().title, "Song 1");
    assert_eq!(q.prev().unwrap().title, "Song 3");
}

#[test]
fn loop_one_repeats_on_auto_advance_but_skips_on_manual_next() {
    let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopOne);
    assert_eq!(q.next(true).unwrap().title, "Song 1");
    assert_eq!(q.next(false).unwrap().title, "Song 2");
}

#[test]
fn sequential_stops_at_end() {
    let mut q = PlayQueue::new(sample_tracks(), PlayMode::Sequential);
    assert_eq!(q.next(true).unwrap().title, "Song 2");
    assert_eq!(q.next(true).unwrap().title, "Song 3");
    assert!(q.next(true).is_none());
}

#[test]
fn filters_by_title_artist_or_bvid() {
    let q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
    assert_eq!(q.filter_indices("artist 2"), vec![1]);
    assert_eq!(q.filter_indices("bv3"), vec![2]);
    assert_eq!(q.filter_indices(""), vec![0, 1, 2]);
}

#[test]
fn append_tracks_preserves_current_selection_and_history() {
    let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
    assert_eq!(q.next(true).unwrap().title, "Song 2");
    let extra = make_track("BV4", 4, "Song 4", "Artist 4");
    q.append_tracks(vec![extra]);
    assert_eq!(q.len(), 4);
    assert_eq!(q.current_index(), Some(1));
    assert_eq!(q.prev().unwrap().title, "Song 1");
}

#[test]
fn append_tracks_deduplicates_existing_and_intra_batch_tracks() {
    let mut q = PlayQueue::new(sample_tracks(), PlayMode::Shuffle);
    let dup_existing = make_track("BV2", 2, "Song 2", "Artist 2");
    let fresh = make_track("BV4", 4, "Song 4", "Artist 4");
    let dup_batch = make_track("BV4", 4, "Song 4", "Artist 4");

    q.append_tracks(vec![dup_existing, fresh, dup_batch]);
    assert_eq!(q.len(), 4);
    assert_eq!(q.shuffle_order.len(), 4);
    let unique: HashSet<usize> = q.shuffle_order.iter().copied().collect();
    assert_eq!(unique.len(), 4);
}

#[test]
fn fisher_yates_shuffle_bag_visits_every_track_once_per_round_without_boundary_repeat() {
    let tracks: Vec<Track> = (1..=8)
        .map(|i| make_track(&format!("BV{i}"), i, &format!("Song {i}"), "Artist"))
        .collect();
    let mut q = PlayQueue::new(tracks, PlayMode::Shuffle);

    // Round 1: initial current + 7 `next()` calls must cover all 8 unique indices.
    let mut round1 = vec![q.current_index().unwrap()];
    for _ in 0..7 {
        q.next(true).unwrap();
        round1.push(q.current_index().unwrap());
    }
    let unique1: HashSet<usize> = round1.iter().copied().collect();
    assert_eq!(unique1.len(), 8);

    let last_of_round1 = *round1.last().unwrap();

    // Round 2: first track must differ from last track of round 1, and cover all 8 unique indices.
    let mut round2 = Vec::new();
    for _ in 0..8 {
        q.next(true).unwrap();
        round2.push(q.current_index().unwrap());
    }
    assert_ne!(round2[0], last_of_round1);
    let unique2: HashSet<usize> = round2.iter().copied().collect();
    assert_eq!(unique2.len(), 8);

    // Stepping backward walks back through the played shuffle sequence.
    let prev_id = q.prev().unwrap().id.clone();
    assert_eq!(prev_id, q.tracks()[round2[6]].id);
}

#[test]
fn history_is_bounded_to_max_len() {
    let mut q = PlayQueue::new(sample_tracks(), PlayMode::LoopAll);
    for _ in 0..(MAX_HISTORY_LEN + 50) {
        q.next(true);
    }
    assert_eq!(q.history.len(), MAX_HISTORY_LEN);
}

#[test]
fn replace_bvid_tracks_expands_in_place_and_preserves_cursor_and_shuffle_bag() {
    let tracks = vec![
        make_track("BV1", 10, "Song 1", "A"),
        make_track("BV2", 0, "MultiP Album", "B"),
        make_track("BV3", 30, "Song 3", "C"),
    ];
    let mut q = PlayQueue::new(tracks, PlayMode::Shuffle);
    // Select BV3 (index 2) before expanding BV2 (index 1).
    q.select_id("BV3:30").unwrap();
    assert_eq!(q.current().unwrap().id, "BV3:30");

    let pages = vec![
        make_track("BV2", 201, "Part 1", "B"),
        make_track("BV2", 202, "Part 2", "B"),
        make_track("BV2", 203, "Part 3", "B"),
    ];
    q.replace_bvid_tracks("BV2", pages);

    assert_eq!(q.len(), 5);
    assert_eq!(q.current().unwrap().id, "BV3:30");
    assert_eq!(q.current_index(), Some(4));
    assert_eq!(q.shuffle_order.len(), 5);
    let shuffle_unique: HashSet<usize> = q.shuffle_order.iter().copied().collect();
    assert_eq!(shuffle_unique.len(), 5);
    assert_eq!(q.shuffle_order[q.shuffle_pos], 4);

    // Expanding the currently playing `cid == 0` entry keeps cursor on its first expanded page.
    let tracks2 = vec![
        make_track("BV1", 10, "Song 1", "A"),
        make_track("BV2", 0, "MultiP Album", "B"),
    ];
    let mut q2 = PlayQueue::new(tracks2, PlayMode::LoopAll);
    q2.select_index(1).unwrap();
    q2.replace_bvid_tracks(
        "BV2",
        vec![
            make_track("BV2", 201, "Part 1", "B"),
            make_track("BV2", 202, "Part 2", "B"),
        ],
    );
    assert_eq!(q2.len(), 3);
    assert_eq!(q2.current().unwrap().id, "BV2:201");
    assert_eq!(q2.current_index(), Some(1));
}
