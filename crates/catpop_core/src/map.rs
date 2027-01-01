//! Grid map: which cells are path, which are buildable, and the ordered
//! route bloons follow from entrance to exit.
//!
//! Maps are written as ASCII so they're easy to edit by hand:
//!   `.` grass (cats can be placed)
//!   `>` `<` `v` `^` path: bloons go right, left, down or up from this cell, so
//!       two stretches of path can lie side by side
//!   `#` path with no direction (only where it can't be mistaken)
//!   `S` entrance (a path cell on the map edge)
//!   `E` exit     (a path cell on the map edge)
//!   `X` blocked  (scenery: no path, no cats)

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Grass,
    Path,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

impl GridPos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum MapError {
    Empty,
    RaggedRows { row: usize },
    UnknownChar { ch: char, x: usize, y: usize },
    MissingEntrance,
    MissingExit,
    /// The path forks or dead-ends at this cell, so the route is ambiguous.
    BadPathAt(GridPos),
    /// Some path cells aren't on the entrance→exit route.
    UnreachablePathCells(usize),
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for MapError {}

#[derive(Debug, Clone)]
pub struct Map {
    pub width: i32,
    pub height: i32,
    cells: Vec<Cell>,
    /// Which way an arrow cell sends bloons.
    ways: Vec<Option<(i32, i32)>>,
    /// Ordered path cells, entrance first, exit last.
    pub route: Vec<GridPos>,
}

impl Map {
    pub fn from_ascii(src: &str) -> Result<Self, MapError> {
        let (mut map, start, exit) = Map::parse(src)?;
        let start = start.ok_or(MapError::MissingEntrance)?;
        let exit = exit.ok_or(MapError::MissingExit)?;
        map.route = map.trace_route(start, exit)?;
        Ok(map)
    }

    /// Only the cells (`#` is a path cell here); the route is left empty for the caller to fill in. For the Cat Wiki's crossroads,
    /// which has four short roads and no single way through.
    pub fn from_ascii_loose(src: &str, route: Vec<GridPos>) -> Result<Self, MapError> {
        let (mut map, _, _) = Map::parse(src)?;
        map.route = route;
        Ok(map)
    }

    fn parse(src: &str) -> Result<(Self, Option<GridPos>, Option<GridPos>), MapError> {
        let rows: Vec<&str> = src
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with("# "))
            .collect();
        if rows.is_empty() {
            return Err(MapError::Empty);
        }
        let width = rows[0].chars().count();
        let height = rows.len();
        let mut cells = Vec::with_capacity(width * height);
        let mut ways = Vec::with_capacity(width * height);
        let (mut start, mut exit) = (None, None);

        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != width {
                return Err(MapError::RaggedRows { row: y });
            }
            for (x, ch) in row.chars().enumerate() {
                let pos = GridPos::new(x as i32, y as i32);
                ways.push(match ch {
                    '>' => Some((1, 0)),
                    '<' => Some((-1, 0)),
                    'v' | 'V' => Some((0, 1)),
                    '^' => Some((0, -1)),
                    _ => None,
                });
                cells.push(match ch {
                    '.' => Cell::Grass,
                    '#' | '>' | '<' | 'v' | 'V' | '^' => Cell::Path,
                    'X' => Cell::Blocked,
                    'S' => {
                        start = Some(pos);
                        Cell::Path
                    }
                    'E' => {
                        exit = Some(pos);
                        Cell::Path
                    }
                    _ => return Err(MapError::UnknownChar { ch, x, y }),
                });
            }
        }

        let map = Map {
            width: width as i32,
            height: height as i32,
            cells,
            ways,
            route: Vec::new(),
        };
        Ok((map, start, exit))
    }

    pub fn cell(&self, p: GridPos) -> Option<Cell> {
        if p.x < 0 || p.y < 0 || p.x >= self.width || p.y >= self.height {
            return None;
        }
        Some(self.cells[(p.y * self.width + p.x) as usize])
    }

    /// Can a cat be placed here (ignoring other cats)?
    pub fn is_buildable(&self, p: GridPos) -> bool {
        self.cell(p) == Some(Cell::Grass)
    }

    fn way(&self, p: GridPos) -> Option<(i32, i32)> {
        self.cell(p).and_then(|_| self.ways[(p.y * self.width + p.x) as usize])
    }

    /// Walk the path from entrance to exit. An arrow says where to go next. From
    /// any other path cell there must be exactly one way on; the entrance goes
    /// straight in from its edge if it can.
    fn trace_route(&self, start: GridPos, exit: GridPos) -> Result<Vec<GridPos>, MapError> {
        const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let step = |p: GridPos, d: (i32, i32)| GridPos::new(p.x + d.0, p.y + d.1);
        let is_path = |p: GridPos| self.cell(p) == Some(Cell::Path);
        let mut route = vec![start];
        let mut seen = std::collections::HashSet::from([(start.x, start.y)]);
        let mut cur = start;

        while cur != exit {
            let next = if let Some(d) = self.way(cur) {
                step(cur, d)
            } else {
                // not back along the path, nor into an arrow that points here
                let on: Vec<(i32, i32)> = DIRS
                    .into_iter()
                    .filter(|&d| {
                        let n = step(cur, d);
                        is_path(n) && !seen.contains(&(n.x, n.y)) && self.way(n) != Some((-d.0, -d.1))
                    })
                    .collect();
                let straight = on.iter().copied().find(|&d| cur == start && self.cell(step(cur, (-d.0, -d.1))).is_none());
                match (on.len(), straight) {
                    (1, _) => step(cur, on[0]),
                    (_, Some(d)) => step(cur, d),
                    _ => return Err(MapError::BadPathAt(cur)),
                }
            };
            // off the path, or round in a circle
            if !is_path(next) || !seen.insert((next.x, next.y)) {
                return Err(MapError::BadPathAt(cur));
            }
            cur = next;
            route.push(cur);
        }

        let total = self.cells.iter().filter(|c| **c == Cell::Path).count();
        if total != route.len() {
            return Err(MapError::UnreachablePathCells(total - route.len()));
        }
        Ok(route)
    }
}

#[cfg(test)]
mod arrow_tests {
    use super::*;

    #[test]
    fn arrows_let_paths_touch() {
        // down, right, back left right underneath, then right again: three rows with no gaps
        let m = Map::from_ascii("S....\n>>>>v\nv<<<<\n>>>>E\n").unwrap();
        assert_eq!(m.route.len(), 16);
        assert_eq!(m.route[5], GridPos::new(4, 1));
        assert_eq!(m.route[6], GridPos::new(4, 2));
        // the same shape without arrows can't be followed
        assert!(Map::from_ascii("S....\n#####\n#####\n####E\n").is_err());
    }

    #[test]
    fn mistakes_are_caught() {
        assert_eq!(Map::from_ascii("S>v.\n.^<.\n...E\n").unwrap_err(), MapError::BadPathAt(GridPos::new(1, 1)));   // a circle
        assert_eq!(Map::from_ascii("S>>.\n...E\n").unwrap_err(), MapError::BadPathAt(GridPos::new(2, 0)));   // onto the grass
        assert_eq!(Map::from_ascii("S>>E\n....\n>>..\n").unwrap_err(), MapError::UnreachablePathCells(2));
    }
}
