//! Games: Sudoku, 2048, Mines. Pure logic, no UI: the controller turns the
//! state into models. Small random generator (xorshift) seeded by the clock.

pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(42);
        Rng(t | 1)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------- Sudoku

pub struct Sudoku {
    pub solution: [u8; 81],
    pub given: [bool; 81],
    pub cells: [u8; 81],
    /// pencil marks, bit n = digit n
    pub notes: [u16; 81],
    pub level: usize,
    pub mistakes: u32,
}

fn sud_ok(g: &[u8; 81], i: usize, d: u8) -> bool {
    let (r, c) = (i / 9, i % 9);
    for k in 0..9 {
        if g[r * 9 + k] == d || g[k * 9 + c] == d {
            return false;
        }
    }
    let (br, bc) = (r / 3 * 3, c / 3 * 3);
    for rr in br..br + 3 {
        for cc in bc..bc + 3 {
            if g[rr * 9 + cc] == d {
                return false;
            }
        }
    }
    true
}

fn sud_fill(g: &mut [u8; 81], rng: &mut Rng) -> bool {
    let Some(i) = g.iter().position(|&v| v == 0) else { return true };
    let mut ds: Vec<u8> = (1..=9).collect();
    rng.shuffle(&mut ds);
    for d in ds {
        if sud_ok(g, i, d) {
            g[i] = d;
            if sud_fill(g, rng) {
                return true;
            }
            g[i] = 0;
        }
    }
    false
}

/// number of solutions, stopping at `limit`
fn sud_count(g: &mut [u8; 81], limit: u32) -> u32 {
    // the empty cell with the fewest candidates first: fast enough on the phone
    let mut best: Option<(usize, u32)> = None;
    for i in 0..81 {
        if g[i] != 0 {
            continue;
        }
        let n = (1..=9).filter(|&d| sud_ok(g, i, d)).count() as u32;
        if n == 0 {
            return 0;
        }
        if best.map(|b| n < b.1).unwrap_or(true) {
            best = Some((i, n));
        }
    }
    let Some((i, _)) = best else { return 1 };
    let mut total = 0;
    for d in 1..=9 {
        if sud_ok(g, i, d) {
            g[i] = d;
            total += sud_count(g, limit - total);
            g[i] = 0;
            if total >= limit {
                break;
            }
        }
    }
    total
}

pub const SUDOKU_LEVELS: [(&str, usize); 4] = [("Easy", 38), ("Medium", 46), ("Hard", 52), ("Expert", 56)];

impl Sudoku {
    pub fn new(level: usize) -> Self {
        let mut rng = Rng::new();
        let mut sol = [0u8; 81];
        sud_fill(&mut sol, &mut rng);
        let mut puzzle = sol;
        let mut order: Vec<usize> = (0..81).collect();
        rng.shuffle(&mut order);
        let target = SUDOKU_LEVELS[level.min(3)].1;
        let mut removed = 0;
        for i in order {
            if removed >= target {
                break;
            }
            let keep = puzzle[i];
            puzzle[i] = 0;
            let mut probe = puzzle;
            if sud_count(&mut probe, 2) == 1 {
                removed += 1;
            } else {
                puzzle[i] = keep;
            }
        }
        let mut given = [false; 81];
        for i in 0..81 {
            given[i] = puzzle[i] != 0;
        }
        Sudoku { solution: sol, given, cells: puzzle, notes: [0; 81], level, mistakes: 0 }
    }

    /// a digit in a cell: true when it is right
    pub fn put(&mut self, i: usize, d: u8) -> bool {
        if self.given[i] {
            return true;
        }
        self.cells[i] = d;
        self.notes[i] = 0;
        if d != 0 && d != self.solution[i] {
            self.mistakes += 1;
            return false;
        }
        if d != 0 {
            // the same digit leaves the notes of its row, column and box
            let (r, c) = (i / 9, i % 9);
            for k in 0..81 {
                let (kr, kc) = (k / 9, k % 9);
                if kr == r || kc == c || (kr / 3 == r / 3 && kc / 3 == c / 3) {
                    self.notes[k] &= !(1 << d);
                }
            }
        }
        true
    }

    pub fn toggle_note(&mut self, i: usize, d: u8) {
        if !self.given[i] && self.cells[i] == 0 {
            self.notes[i] ^= 1 << d;
        }
    }

    pub fn hint(&mut self, sel: usize) -> Option<usize> {
        let i = if !self.given[sel] && self.cells[sel] != self.solution[sel] {
            sel
        } else {
            (0..81).find(|&k| self.cells[k] != self.solution[k])?
        };
        self.cells[i] = self.solution[i];
        self.notes[i] = 0;
        Some(i)
    }

    pub fn wrong(&self, i: usize) -> bool {
        self.cells[i] != 0 && self.cells[i] != self.solution[i]
    }

    pub fn solved(&self) -> bool {
        self.cells == self.solution
    }

    /// how many of digit d are placed right (the pad greys out complete digits)
    pub fn count(&self, d: u8) -> usize {
        (0..81).filter(|&i| self.cells[i] == d && self.solution[i] == d).count()
    }
}

// ---------------------------------------------------------------- 2048

pub struct Twenty {
    pub cells: [u32; 16],
    pub score: u32,
    pub best: u32,
    pub won: bool,
    /// cell that just appeared, cells that just merged (for the animation)
    pub fresh: Option<usize>,
    pub merged: [bool; 16],
    rng: Rng,
}

impl Twenty {
    pub fn new(best: u32) -> Self {
        let mut t = Twenty { cells: [0; 16], score: 0, best, won: false, fresh: None, merged: [false; 16], rng: Rng::new() };
        t.spawn();
        t.spawn();
        t
    }

    fn spawn(&mut self) {
        let empty: Vec<usize> = (0..16).filter(|&i| self.cells[i] == 0).collect();
        if empty.is_empty() {
            return;
        }
        let i = empty[self.rng.below(empty.len())];
        self.cells[i] = if self.rng.below(10) == 0 { 4 } else { 2 };
        self.fresh = Some(i);
    }

    /// dir: 0 left, 1 right, 2 up, 3 down. True when something moved
    pub fn slide(&mut self, dir: u8) -> bool {
        let mut moved = false;
        self.merged = [false; 16];
        for line in 0..4 {
            let idx: [usize; 4] = match dir {
                0 => [line * 4, line * 4 + 1, line * 4 + 2, line * 4 + 3],
                1 => [line * 4 + 3, line * 4 + 2, line * 4 + 1, line * 4],
                2 => [line, line + 4, line + 8, line + 12],
                _ => [line + 12, line + 8, line + 4, line],
            };
            let vals: Vec<u32> = idx.iter().map(|&i| self.cells[i]).filter(|&v| v != 0).collect();
            let mut out: Vec<(u32, bool)> = Vec::new();
            let mut k = 0;
            while k < vals.len() {
                if k + 1 < vals.len() && vals[k] == vals[k + 1] {
                    let v = vals[k] * 2;
                    self.score += v;
                    if v == 2048 {
                        self.won = true;
                    }
                    out.push((v, true));
                    k += 2;
                } else {
                    out.push((vals[k], false));
                    k += 1;
                }
            }
            for (n, &i) in idx.iter().enumerate() {
                let (v, m) = out.get(n).copied().unwrap_or((0, false));
                if self.cells[i] != v {
                    moved = true;
                }
                self.cells[i] = v;
                self.merged[i] = m;
            }
        }
        if moved {
            self.spawn();
            self.best = self.best.max(self.score);
        } else {
            self.fresh = None;
        }
        moved
    }

    pub fn over(&self) -> bool {
        if self.cells.contains(&0) {
            return false;
        }
        for i in 0..16 {
            let (r, c) = (i / 4, i % 4);
            if c < 3 && self.cells[i] == self.cells[i + 1] {
                return false;
            }
            if r < 3 && self.cells[i] == self.cells[i + 4] {
                return false;
            }
        }
        true
    }
}

// ---------------------------------------------------------------- Mines

pub const MINES_LEVELS: [(&str, usize, usize, usize); 3] = [("Easy", 9, 9, 10), ("Medium", 9, 14, 24), ("Hard", 10, 16, 36)];

pub struct Mines {
    pub cols: usize,
    pub rows: usize,
    pub mines: usize,
    pub mine: Vec<bool>,
    pub open: Vec<bool>,
    pub flag: Vec<bool>,
    pub near: Vec<u8>,
    pub started: bool,
    pub lost: Option<usize>,
    pub won: bool,
    pub level: usize,
}

impl Mines {
    pub fn new(level: usize) -> Self {
        let (_, cols, rows, mines) = MINES_LEVELS[level.min(2)];
        let n = cols * rows;
        Mines { cols, rows, mines, mine: vec![false; n], open: vec![false; n], flag: vec![false; n], near: vec![0; n], started: false, lost: None, won: false, level }
    }

    fn around(&self, i: usize) -> Vec<usize> {
        let (r, c) = ((i / self.cols) as i32, (i % self.cols) as i32);
        let mut v = Vec::new();
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let (rr, cc) = (r + dr, c + dc);
                if rr >= 0 && cc >= 0 && rr < self.rows as i32 && cc < self.cols as i32 {
                    v.push(rr as usize * self.cols + cc as usize);
                }
            }
        }
        v
    }

    /// mines placed at the first tap: never on it or around it
    fn place(&mut self, first: usize) {
        let mut rng = Rng::new();
        let mut safe = self.around(first);
        safe.push(first);
        let mut cells: Vec<usize> = (0..self.mine.len()).filter(|i| !safe.contains(i)).collect();
        rng.shuffle(&mut cells);
        for &i in cells.iter().take(self.mines) {
            self.mine[i] = true;
        }
        for i in 0..self.mine.len() {
            self.near[i] = self.around(i).iter().filter(|&&k| self.mine[k]).count() as u8;
        }
        self.started = true;
    }

    pub fn reveal(&mut self, i: usize) {
        if self.lost.is_some() || self.won || self.flag[i] {
            return;
        }
        if !self.started {
            self.place(i);
        }
        if self.open[i] {
            // a number with all its flags set: open the rest around it
            let flags = self.around(i).iter().filter(|&&k| self.flag[k]).count() as u8;
            if self.near[i] > 0 && flags == self.near[i] {
                for k in self.around(i) {
                    if !self.open[k] && !self.flag[k] {
                        self.reveal(k);
                    }
                }
            }
            return;
        }
        if self.mine[i] {
            self.lost = Some(i);
            return;
        }
        let mut stack = vec![i];
        while let Some(k) = stack.pop() {
            if self.open[k] || self.flag[k] {
                continue;
            }
            self.open[k] = true;
            if self.near[k] == 0 {
                for j in self.around(k) {
                    if !self.open[j] && !self.mine[j] {
                        stack.push(j);
                    }
                }
            }
        }
        let closed = self.open.iter().filter(|o| !**o).count();
        if closed == self.mines {
            self.won = true;
        }
    }

    pub fn toggle_flag(&mut self, i: usize) {
        if !self.open[i] && self.lost.is_none() && !self.won {
            self.flag[i] = !self.flag[i];
        }
    }

    pub fn flags_left(&self) -> i32 {
        self.mines as i32 - self.flag.iter().filter(|f| **f).count() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sudoku_unique_and_solvable() {
        let s = Sudoku::new(1);
        let mut g = s.cells;
        assert_eq!(sud_count(&mut g, 2), 1);
        for i in 0..81 {
            if s.given[i] {
                assert_eq!(s.cells[i], s.solution[i]);
            }
        }
    }

    #[test]
    fn twenty_merges_once() {
        let mut t = Twenty::new(0);
        t.cells = [2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        t.slide(0);
        assert_eq!(&t.cells[0..2], &[4, 4]);
        assert_eq!(t.score, 8);
    }

    #[test]
    fn mines_first_tap_is_safe() {
        let mut m = Mines::new(0);
        m.reveal(40);
        assert!(m.lost.is_none());
        assert!(m.open[40]);
    }
}
