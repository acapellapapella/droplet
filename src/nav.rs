pub const COLS: usize = 3;
pub const ROWS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Grid,
    Recent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    Up,
    Down,
    PageUp,
    PageDown,
    Tab,
}

#[derive(Debug, Clone, Copy)]
pub struct Lens {
    pub grid: usize,
    pub recent: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub zone: Zone,
    pub index: usize,
}

impl Default for Selection {
    fn default() -> Self {
        Self::grid(0)
    }
}

fn row(index: usize) -> usize {
    index / COLS
}

impl Selection {
    pub const fn grid(index: usize) -> Self {
        Self {
            zone: Zone::Grid,
            index,
        }
    }

    pub const fn recent(index: usize) -> Self {
        Self {
            zone: Zone::Recent,
            index,
        }
    }

    pub fn is(&self, zone: Zone, index: usize) -> bool {
        self.zone == zone && self.index == index
    }

    pub fn step(self, mv: Move, n: Lens) -> Self {
        match self.zone {
            _ if mv == Move::Tab => self.tab(n),
            Zone::Recent => self.step_recent(mv, n),
            Zone::Grid if n.grid == 0 => self,
            Zone::Grid => self.step_grid(mv, n),
        }
    }

    fn tab(self, n: Lens) -> Self {
        if self.zone == Zone::Grid && n.recent > 0 {
            Self::recent(0)
        } else if n.grid > 0 {
            Self::grid(0)
        } else {
            self
        }
    }

    fn step_recent(self, mv: Move, n: Lens) -> Self {
        let i = self.index;
        match mv {
            Move::Right if n.grid > 0 => Self::grid((i * COLS).min(row(n.grid - 1) * COLS)),
            Move::Up if n.recent > 0 => Self::recent((i + n.recent - 1) % n.recent),
            Move::Down if n.recent > 0 => Self::recent((i + 1) % n.recent),
            _ => self,
        }
    }

    fn step_grid(self, mv: Move, n: Lens) -> Self {
        let (i, last) = (self.index, n.grid - 1);
        match mv {
            Move::Left if i % COLS == 0 => {
                if n.recent > 0 {
                    Self::recent((row(i) % ROWS).min(n.recent - 1))
                } else {
                    self
                }
            }
            Move::Left => Self::grid(i - 1),
            Move::Right => Self::grid((i + 1).min(last)),
            Move::Up => i.checked_sub(COLS).map_or(self, Self::grid),
            Move::Down if i + COLS <= last => Self::grid(i + COLS),
            Move::Down if row(i) < row(last) => Self::grid(last),
            Move::Down => self,
            Move::PageUp => Self::grid(i.saturating_sub(COLS * ROWS)),
            Move::PageDown => Self::grid((i + COLS * ROWS).min(last)),
            Move::Tab => unreachable!("handled in step"),
        }
    }

    pub fn fit_recent(self, n: Lens) -> Self {
        match self.zone {
            Zone::Recent if n.recent == 0 => Self::grid(0),
            Zone::Recent => Self::recent(self.index.min(n.recent - 1)),
            Zone::Grid => self,
        }
    }
}
