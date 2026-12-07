use droplet::nav::*;

const N: Lens = Lens { grid: 8, recent: 3 };

fn walk(start: Selection, moves: &[Move], n: Lens) -> Selection {
    moves.iter().fold(start, |s, &m| s.step(m, n))
}

#[test]
fn grid_moves() {
    use Move::*;
    assert_eq!(
        walk(Selection::grid(0), &[Right, Right, Right], N),
        Selection::grid(3)
    );
    assert_eq!(walk(Selection::grid(4), &[Up], N), Selection::grid(1));
    assert_eq!(walk(Selection::grid(1), &[Up], N), Selection::grid(1));
    assert_eq!(walk(Selection::grid(7), &[Right], N), Selection::grid(7));
}

#[test]
fn down_into_short_last_row() {
    assert_eq!(Selection::grid(5).step(Move::Down, N), Selection::grid(7));
    assert_eq!(Selection::grid(6).step(Move::Down, N), Selection::grid(6));
}

#[test]
fn crossing_between_zones() {
    assert_eq!(Selection::grid(3).step(Move::Left, N), Selection::recent(1));
    assert_eq!(
        Selection::recent(1).step(Move::Right, N),
        Selection::grid(3)
    );
    assert_eq!(
        Selection::recent(2).step(Move::Right, N),
        Selection::grid(6)
    );
    let no_recent = Lens { recent: 0, ..N };
    assert_eq!(
        Selection::grid(3).step(Move::Left, no_recent),
        Selection::grid(3)
    );
}

#[test]
fn recent_wraps() {
    assert_eq!(Selection::recent(0).step(Move::Up, N), Selection::recent(2));
    assert_eq!(
        Selection::recent(2).step(Move::Down, N),
        Selection::recent(0)
    );
    assert_eq!(
        Selection::recent(1).step(Move::Left, N),
        Selection::recent(1)
    );
}

#[test]
fn tab_and_pages() {
    assert_eq!(Selection::grid(5).step(Move::Tab, N), Selection::recent(0));
    assert_eq!(Selection::recent(2).step(Move::Tab, N), Selection::grid(0));
    let long = Lens {
        grid: 40,
        recent: 0,
    };
    assert_eq!(
        Selection::grid(1).step(Move::PageDown, long),
        Selection::grid(13)
    );
    assert_eq!(
        Selection::grid(38).step(Move::PageDown, long),
        Selection::grid(39)
    );
    assert_eq!(
        Selection::grid(5).step(Move::PageUp, long),
        Selection::grid(0)
    );
}

#[test]
fn empty_grid_stays() {
    let empty = Lens { grid: 0, recent: 0 };
    for m in [Move::Left, Move::Right, Move::Up, Move::Down, Move::Tab] {
        assert_eq!(Selection::grid(0).step(m, empty), Selection::grid(0));
    }
}

#[test]
fn fit_after_forget() {
    let n = Lens { grid: 8, recent: 2 };
    assert_eq!(Selection::recent(2).fit_recent(n), Selection::recent(1));
    assert_eq!(
        Selection::recent(0).fit_recent(Lens { recent: 0, ..n }),
        Selection::grid(0)
    );
    assert_eq!(Selection::grid(4).fit_recent(n), Selection::grid(4));
}
