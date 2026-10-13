use algoforge::collections::arena_linked_list::ArenaList;

fn main() {
    let mut playlist = ArenaList::new();
    for track in ["intro", "verse", "chorus"] {
        playlist.push_back(track);
    }
    playlist.push_front("overture");
    println!("playlist: {:?}", playlist.iter().collect::<Vec<_>>());

    // Dropping the last track and adding a new one reuses the freed slot.
    println!("removed from back: {:?}", playlist.pop_back());
    playlist.push_back("outro");
    println!(
        "after edit: {:?} ({} tracks)",
        playlist.iter().collect::<Vec<_>>(),
        playlist.len()
    );

    while let Some(track) = playlist.pop_front() {
        println!("playing {track}");
    }
}
