// Learn Rust in Y minutes, Advent of Code edition.
//
//   cargo run --example x_in_y      run every section and print the results
//   cargo test --example x_in_y     run the tests at the bottom
//
// The Guide: AoC problem categories, roughly easiest to hardest by Part Two solve times.
//
//   A. Warmups, Grammar, Strings, Math
//   B. Spatial, Image Processing, Cellular Automata, Grids
//   C. Graphs, Pathfinding, Breadth-first Search, Depth-first Search
//   D. Dynamic Programming, Memoization, Optimization, Logic
//   E. Bitwise Arithmetic, Virtual Machines, Reverse Engineering
//   F. Simulation, Input, Scaling
//
// Where each category lives in this file:
//
//   A: 1 bindings · 2 strings · 3 control_flow · 4 functions · 5 ownership
//      6 options · 7 vecs · 8 iterators · 9 maps · 10 structs · 15 numbers · 17 grammar
//   B: 11 enums · 12 grids · 18 automata · 19 image
//   C: 13 search · 20 dfs_topo
//   D: 14 recursion · 21 dp · 22 logic · 27 solver
//   E: 23 bits · 24 vm
//   F: 25 simulation · 26 scaling · 16 AoC-shaped day

#![allow(unused)] // demo code has throwaway variables

use std::cmp::Reverse; // wraps a value to flip its ordering (turns BinaryHeap into a min-heap)
use std::collections::{BTreeMap, BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt;
use std::str::FromStr;

// ---------- 1. bindings ----------
fn bindings() {
    let x = 5; // immutable by default
    let mut y = 10; // `mut` lets you change it
    y += x;
    let x = x * 2; // shadowing: a new `x` that hides the old one (here 10)
    let big: u64 = 1_000_000_000_000; // underscores are just for readability
    let signed: i64 = -42; // i64 is a safe default for AoC math
    let idx: usize = 3; // usize is what indexing uses
    let f = 3.5_f64;
    let c = 'a'; // char = one Unicode scalar, single quotes
    let t = true;
    let tup = (1, "two", 3.0);
    let (a, b, _) = tup; // destructure; `_` ignores a slot
    let arr = [0; 5]; // fixed-size array: five zeros
    println!("{x} {y} {big} {signed} {idx} {f} {c} {t} {a} {b} {arr:?} {}", tup.1);
    // {:>5} right-align · {:<5} left-align · {:05} zero-pad · {:.2} 2 decimals · {:#?} pretty debug
    println!("{:>5}|{:<5}|{:05}|{:.2}|{:#?}", 42, 42, 42, 3.14159, (1, 2));
}

// ---------- 2. strings ----------
fn strings() {
    let s: &str = "hello world"; // &str: a borrowed view into text
    let mut owned: String = String::from("hi"); // String: owned and growable
    owned.push_str(" there");
    owned.push('!');
    let joined = format!("{s} / {owned}"); // format! builds a String like println!

    let words: Vec<&str> = s.split_whitespace().collect(); // ["hello", "world"]
    let (left, right) = "a: b c".split_once(": ").unwrap(); // splits at the first match only
    let n: i32 = "42".parse().unwrap(); // the type annotation picks what to parse into
    let nums: Vec<i64> = "1,2,3".split(',').map(|p| p.parse().unwrap()).collect();
    let chars: Vec<char> = "abc".chars().collect(); // Vec<char> gives O(1) indexing
    let digit = '7'.to_digit(10).unwrap(); // char -> number
    let bytes = "AZ".as_bytes(); // ASCII bytes, handy for b'a'-style arithmetic
    let trimmed = "  x  ".trim();
    let rest = "Game 12".strip_prefix("Game ").unwrap(); // None if the prefix is missing
    let has = s.contains("wor") && s.starts_with('h');
    let rev: String = s.chars().rev().collect();
    let sub = &s[0..5]; // byte slicing: fine for ASCII, panics mid-character on Unicode
    println!("{joined} {words:?} {left} {right} {n} {nums:?} {chars:?} {digit} {bytes:?} {trimmed} {rest} {has} {rev} {sub}");
}

// ---------- 3. control flow ----------
fn control_flow() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" }; // `if` is an expression

    for i in 0..3 {} // 0, 1, 2 (end excluded)
    for i in (0..=10).rev().step_by(5) { print!("{i} "); } // ..= includes the end: 10 5 0
    let mut count = 0;
    while count < 3 { count += 1; }
    let found = loop {
        count += 1;
        if count == 10 { break count * 2; } // `break value` returns from a `loop`
    };
    'outer: for i in 0..5 { // labels let you break out of nested loops
        for j in 0..5 {
            if i * j == 6 { println!("\n{i}*{j}"); break 'outer; }
        }
    }
    let label = match n { // match must cover every case
        0 => "zero",
        1 | 2 => "small", // `|` = or
        3..=9 => "digit", // ranges
        x if x < 0 => "negative", // match guard
        _ => "big", // catch-all
    };
    println!("{kind} {found} {label}");
}

// ---------- 4. functions & closures ----------
fn add(a: i64, b: i64) -> i64 { a + b } // last expression (no `;`) is the return value
fn sum_slice(xs: &[i64]) -> i64 { xs.iter().sum() } // take &[T], not &Vec<T>
fn bump(xs: &mut Vec<i64>) { xs.push(99); } // &mut to modify the caller's data
fn apply<F: Fn(i64) -> i64>(f: F, x: i64) -> i64 { f(x) } // generic over any callable
fn make_adder(k: i64) -> impl Fn(i64) -> i64 { move |x| x + k } // `move` copies k into the closure

fn functions() {
    let mut v = vec![1, 2, 3];
    bump(&mut v);
    let double = |x| x * 2; // closure; types are inferred
    let mut total = 0;
    let mut acc = |x: i64| total += x; // a closure that mutates captured state must be `mut`
    acc(5);
    acc(6);
    println!("{} {} {v:?} {} {} {total}", add(1, 2), sum_slice(&v), apply(double, 21), make_adder(10)(5));
}

// ---------- 5. ownership & borrowing ----------
fn ownership() {
    let a = String::from("x");
    let b = a.clone(); // deep copy
    let c = a; // move: `a` can't be used after this
    let r1 = &c; // any number of shared borrows...
    let r2 = &c;
    let mut m = String::from("m");
    { let rm = &mut m; rm.push('!'); } // ...or exactly one mutable borrow, never both at once
    let len = takes_ref(&m);
    let back = takes_and_gives(b); // b moves in, a new String comes back out
    println!("{r1} {r2} {m} {len} {back}");
}
fn takes_ref(s: &str) -> usize { s.len() } // &String auto-converts to &str
fn takes_and_gives(s: String) -> String { s + "?" }

// ---------- 6. Option & Result ----------
fn first_even(xs: &[i32]) -> Option<i32> { xs.iter().copied().find(|x| x % 2 == 0) } // Some(x) or None
fn parse_pair(s: &str) -> Result<(i32, i32), String> { // Ok(value) or Err(error)
    let (a, b) = s.split_once(',').ok_or("no comma")?; // `?` returns early on None/Err
    let a = a.trim().parse::<i32>().map_err(|e| e.to_string())?; // map_err converts the error type
    let b = b.trim().parse::<i32>().map_err(|e| e.to_string())?;
    Ok((a, b))
}

fn options() {
    let o = first_even(&[1, 3, 4]);
    if let Some(x) = o { println!("got {x}"); } // run only if it matches
    let Some(y) = first_even(&[2]) else { return }; // let-else: bind or bail out
    let z = first_even(&[1]).unwrap_or(-1); // default value instead of a panic
    let w = o.map(|x| x * 10).filter(|x| *x > 5).unwrap_or_default();
    match parse_pair("3, 4") {
        Ok((a, b)) => println!("{a} {b}"),
        Err(e) => println!("err {e}"),
    }
    let bad = parse_pair("nope");
    // collecting into Option<Vec<_>> gives None if any item is None
    let all: Option<Vec<i32>> = ["1", "2", "x"].iter().map(|s| s.parse().ok()).collect();
    println!("{y} {z} {w} {bad:?} {all:?} {}", bad.is_err());
}

// ---------- 7. Vec & slices ----------
fn vecs() {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.extend([1, 4, 1, 5, 9, 2, 6]);
    let last = v.pop(); // Option: None if empty
    let first = v[0]; // panics if out of bounds
    let safe = v.get(100).copied(); // None instead of a panic; .copied() ends the borrow of v
    v.sort();
    v.dedup(); // removes *consecutive* duplicates, so sort first
    v.sort_by(|a, b| b.cmp(a)); // descending
    v.sort_by_key(|x| (x % 3, *x)); // sort by a tuple key = multi-level sort
    v.retain(|x| *x != 4); // keep only matching items, in place
    v.swap(0, 1);
    v.reverse();
    let pos = v.iter().position(|&x| x == 5); // index of the first match
    let has = v.contains(&9);
    let (lo, hi) = v.split_at(2);
    let windows: Vec<i32> = v.windows(2).map(|w| w[1] - w[0]).collect(); // overlapping pairs
    let chunks: Vec<Vec<i32>> = v.chunks(2).map(|c| c.to_vec()).collect(); // non-overlapping groups
    let grid = vec![vec!['.'; 4]; 3]; // 3 rows x 4 cols
    let mut sorted = vec![5, 1, 3];
    sorted.sort_unstable(); // faster when equal items don't need to keep their order
    let bs = sorted.binary_search(&3); // Ok(index) if found, Err(insert_at) if not
    println!("{v:?} {last:?} {first} {safe:?} {pos:?} {has} {lo:?} {hi:?} {windows:?} {chunks:?} {} {bs:?}", grid.len());
}

// ---------- 8. iterators ----------
fn iterators() {
    let v = vec![3, 1, 4, 1, 5, 9, 2, 6];
    // iterators are lazy: nothing runs until a consumer like sum/collect/count
    let sum: i32 = v.iter().sum();
    let prod: i64 = v.iter().map(|&x| x as i64).product(); // widen before multiplying to avoid overflow
    let evens: Vec<i32> = v.iter().filter(|&&x| x % 2 == 0).cloned().collect(); // filter gets &&i32
    let squares: Vec<i32> = v.iter().map(|x| x * x).collect();
    let max = v.iter().max().unwrap();
    let min_by = v.iter().min_by_key(|&&x| (x - 5).abs()).unwrap(); // closest to 5
    let cnt = v.iter().filter(|&&x| x > 3).count();
    let any = v.iter().any(|&x| x == 9);
    let all = v.iter().all(|&x| x > 0);
    let folded = v.iter().fold(0, |acc, x| acc * 10 + x); // reduce with a starting value
    let indexed: Vec<(usize, &i32)> = v.iter().enumerate().take(2).collect();
    let zipped: Vec<(i32, char)> = v.iter().copied().zip("abc".chars()).collect(); // stops at the shorter one
    let flat: Vec<i32> = vec![vec![1, 2], vec![3]].into_iter().flatten().collect();
    let fm: Vec<char> = ["ab", "cd"].iter().flat_map(|s| s.chars()).collect();
    let skipped: Vec<_> = v.iter().skip(2).step_by(3).collect();
    let tw: Vec<_> = v.iter().take_while(|&&x| x != 5).collect();
    let pairs: Vec<(i32, i32)> = (0..3).flat_map(|i| (i + 1..3).map(move |j| (i, j))).collect(); // every unordered pair
    let fm2: Vec<i32> = ["1", "x", "3"].iter().filter_map(|s| s.parse().ok()).collect(); // keep only successes
    let scan: Vec<i32> = v.iter().scan(0, |s, &x| { *s += x; Some(*s) }).collect(); // running total
    let joined = v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("-");
    let (small, big): (Vec<i32>, Vec<i32>) = v.iter().partition(|&&x| x < 4);
    let mut peek = v.iter().peekable(); // look at the next item without consuming it
    while let Some(x) = peek.next() {
        if peek.peek() == Some(&&1) { print!("[{x} before 1] "); }
    }
    println!("\n{sum} {prod} {evens:?} {squares:?} {max} {min_by} {cnt} {any} {all} {folded} {indexed:?} {zipped:?} {flat:?} {fm:?} {skipped:?} {tw:?} {pairs:?} {fm2:?} {scan:?} {joined} {small:?} {big:?}");
}

// ---------- 9. HashMap / HashSet ----------
fn maps() {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in "mississippi".chars() { *counts.entry(c).or_insert(0) += 1; } // the counting idiom
    let mut groups: HashMap<bool, Vec<i32>> = HashMap::new();
    for x in 1..=6 { groups.entry(x % 2 == 0).or_default().push(x); } // the grouping idiom
    let s_count = counts.get(&'s').copied().unwrap_or(0); // get returns Option<&V>
    let has_z = counts.contains_key(&'z');
    if let Some(v) = counts.get_mut(&'m') { *v += 100; }
    counts.remove(&'p');
    let mut keys: Vec<_> = counts.keys().collect();
    keys.sort(); // HashMap order is random; sort (or use BTreeMap) for stable output
    let from_iter: HashMap<&str, i32> = [("a", 1), ("b", 2)].into_iter().collect();
    for (k, v) in &from_iter { print!("{k}={v} "); }

    let a: HashSet<i32> = [1, 2, 3].into();
    let b: HashSet<i32> = [2, 3, 4].into_iter().collect();
    let inter: Vec<_> = a.intersection(&b).collect();
    let uni = a.union(&b).count();
    let mut seen = HashSet::new();
    let first_new = seen.insert((0, 0)); // insert returns true if the value was new
    let again = seen.insert((0, 0)); // false: it was already there
    println!("\n{counts:?} {groups:?} {s_count} {has_z} {keys:?} {inter:?} {uni} {first_new} {again}");
}

// ---------- 10. structs, impl, traits ----------
// derive generates common traits; Hash + Eq let a Point be a HashMap key, Ord lets it be sorted
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
struct Point { x: i64, y: i64 }

impl Point {
    const ORIGIN: Point = Point { x: 0, y: 0 };
    fn new(x: i64, y: i64) -> Self { Self { x, y } } // field shorthand: `x` means `x: x`
    fn manhattan(&self, o: &Point) -> i64 { (self.x - o.x).abs() + (self.y - o.y).abs() }
    fn step(&mut self, d: Dir) { let (dx, dy) = d.delta(); self.x += dx; self.y += dy; }
}

impl std::ops::Add for Point { // operator overloading: lets you write p + q
    type Output = Point;
    fn add(self, o: Point) -> Point { Point::new(self.x + o.x, self.y + o.y) }
}

impl fmt::Display for Point { // controls how "{}" prints it
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "({}, {})", self.x, self.y) }
}

impl FromStr for Point { // lets you write "3,4".parse::<Point>()
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s.split_once(',').ok_or("bad")?;
        Ok(Point::new(x.parse().map_err(|_| "x")?, y.parse().map_err(|_| "y")?))
    }
}

trait Shape { fn area(&self) -> f64; fn name(&self) -> String { "shape".into() } } // name has a default
struct Sq(f64); // tuple struct: fields are .0, .1, ...
struct Circle { r: f64 }
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } fn name(&self) -> String { "sq".into() } }
impl Shape for Circle { fn area(&self) -> f64 { 3.14159 * self.r * self.r } } // keeps the default name
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 { shapes.iter().map(|s| s.area()).sum() } // dyn = mixed types
fn biggest<T: PartialOrd + Copy>(xs: &[T]) -> T { xs.iter().copied().fold(xs[0], |m, x| if x > m { x } else { m }) }

fn structs() {
    let mut p = Point::new(1, 2);
    p.step(Dir::Right);
    let q: Point = "3,-4".parse().unwrap();
    let sum = p + q;
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Sq(2.0)), Box::new(Circle { r: 1.0 })];
    let names: Vec<String> = shapes.iter().map(|s| s.name()).collect();
    println!("{p:?} {q} {sum} {} {} {:.2} {names:?} {} {:?}", p.manhattan(&Point::ORIGIN), p == q, total_area(&shapes), biggest(&[3, 9, 2]), Point::default());
}

// ---------- 11. enums ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dir { Up, Down, Left, Right }

impl Dir {
    const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left]; // clockwise order
    fn delta(self) -> (i64, i64) { // y grows downward, as in most AoC grids
        match self { Dir::Up => (0, -1), Dir::Down => (0, 1), Dir::Left => (-1, 0), Dir::Right => (1, 0) }
    }
    fn turn_right(self) -> Dir {
        match self { Dir::Up => Dir::Right, Dir::Right => Dir::Down, Dir::Down => Dir::Left, Dir::Left => Dir::Up }
    }
    fn from_char(c: char) -> Option<Dir> {
        Some(match c { 'U' | '^' => Dir::Up, 'D' | 'v' => Dir::Down, 'L' | '<' => Dir::Left, 'R' | '>' => Dir::Right, _ => return None })
    }
}

#[derive(Debug)]
enum Instr { Noop, Add(i64), Jump { offset: i64, cond: bool } } // variants can carry data

fn parse_instr(line: &str) -> Instr {
    let parts: Vec<&str> = line.split_whitespace().collect();
    match parts.as_slice() { // slice patterns: match on the shape of the split line
        ["noop"] => Instr::Noop,
        ["add", n] => Instr::Add(n.parse().unwrap()),
        ["jmp", n, c] => Instr::Jump { offset: n.parse().unwrap(), cond: *c == "if" },
        _ => panic!("bad line {line}"),
    }
}

fn enums() {
    let prog: Vec<Instr> = "noop\nadd 5\njmp -1 if".lines().map(parse_instr).collect();
    let mut acc = 0;
    for ins in &prog {
        match ins {
            Instr::Noop => {}
            Instr::Add(n) => acc += n,
            Instr::Jump { offset, cond: true } => acc += offset * 100, // match on a field's value
            Instr::Jump { .. } => {} // `..` ignores the remaining fields
        }
    }
    let dirs: Vec<Dir> = "^>v<x".chars().filter_map(Dir::from_char).collect(); // 'x' is dropped
    println!("{prog:?} {acc} {dirs:?} {:?} {:?}", Dir::Up.turn_right(), Dir::ALL);
}

// ---------- 12. grids ----------
fn grids() {
    let input = "#.#\n.S.\n#..";
    let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect(); // grid[row][col]
    let (h, w) = (grid.len(), grid[0].len());
    let start = (0..h).flat_map(|r| (0..w).map(move |c| (r, c))).find(|&(r, c)| grid[r][c] == 'S').unwrap();

    let neighbors = |r: usize, c: usize| {
        [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(move |(dr, dc)| {
            let nr = r.checked_add_signed(dr as isize)?; // None instead of underflowing below 0
            let nc = c.checked_add_signed(dc as isize)?;
            (nr < h && nc < w).then_some((nr, nc)) // bool -> Option
        })
    };
    let open: Vec<_> = neighbors(start.0, start.1).filter(|&(r, c)| grid[r][c] != '#').collect();

    // a HashMap grid: sparse, allows negative coords, and out-of-bounds is just None
    let mut map: HashMap<(i64, i64), char> = HashMap::new();
    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() { map.insert((r as i64, c as i64), ch); }
    }
    let walls = map.values().filter(|&&c| c == '#').count();
    let outside = map.get(&(-1, 0)).is_none();

    let transposed: Vec<String> = (0..w).map(|c| grid.iter().map(|row| row[c]).collect()).collect(); // columns as strings
    let rendered = grid.iter().map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("\n");
    println!("{start:?} {open:?} {walls} {outside} {transposed:?}\n{rendered}");
}

// ---------- 13. BFS / Dijkstra ----------
// BFS: shortest path when every step costs 1
fn bfs(grid: &[Vec<u8>], start: (usize, usize), goal: (usize, usize)) -> Option<usize> {
    let mut dist = HashMap::from([(start, 0)]); // doubles as the visited set
    let mut q = VecDeque::from([start]); // FIFO queue
    while let Some((r, c)) = q.pop_front() {
        if (r, c) == goal { return dist.get(&goal).copied(); }
        let d = dist[&(r, c)];
        // wrapping_sub turns 0 - 1 into usize::MAX, which the bounds check below rejects
        for (nr, nc) in [(r.wrapping_sub(1), c), (r + 1, c), (r, c.wrapping_sub(1)), (r, c + 1)] {
            if nr < grid.len() && nc < grid[0].len() && grid[nr][nc] != b'#' && !dist.contains_key(&(nr, nc)) {
                dist.insert((nr, nc), d + 1);
                q.push_back((nr, nc));
            }
        }
    }
    None
}

// Dijkstra: shortest path with weighted edges
fn dijkstra(adj: &HashMap<u32, Vec<(u32, u64)>>, src: u32) -> HashMap<u32, u64> {
    let mut best = HashMap::from([(src, 0)]);
    let mut heap = BinaryHeap::from([Reverse((0u64, src))]); // Reverse makes it pop the smallest first
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > best[&u] { continue; } // stale entry: a shorter path was already found
        for &(v, w) in adj.get(&u).into_iter().flatten() { // into_iter().flatten() treats a missing key as no edges
            let nd = d + w;
            if best.get(&v).is_none_or(|&old| nd < old) {
                best.insert(v, nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    best
}

fn search() {
    let grid: Vec<Vec<u8>> = ["..#", ".##", "..."].iter().map(|l| l.bytes().collect()).collect();
    let adj = HashMap::from([(1, vec![(2, 7), (3, 2)]), (3, vec![(2, 1)])]);
    println!("{:?} {:?}", bfs(&grid, (0, 0), (2, 2)), dijkstra(&adj, 1));
}

// ---------- 14. recursion & memo ----------
// count paths through a DAG; memo caches each node's answer so it's computed once
fn count_paths(node: &str, graph: &HashMap<&str, Vec<&str>>, memo: &mut HashMap<String, u64>) -> u64 {
    if node == "out" { return 1; }
    if let Some(&v) = memo.get(node) { return v; }
    let total = graph.get(node).map_or(0, |ns| ns.iter().map(|n| count_paths(n, graph, memo)).sum());
    memo.insert(node.to_string(), total);
    total
}

fn permutations(items: &[i32]) -> Vec<Vec<i32>> {
    if items.len() <= 1 { return vec![items.to_vec()]; }
    (0..items.len()).flat_map(|i| { // pick each item as the head, then permute the rest
        let mut rest = items.to_vec();
        let x = rest.remove(i);
        permutations(&rest).into_iter().map(move |mut p| { p.insert(0, x); p })
    }).collect()
}

fn recursion() {
    let graph = HashMap::from([("you", vec!["a", "b"]), ("a", vec!["out", "b"]), ("b", vec!["out"])]);
    let mut memo = HashMap::new();
    println!("{} {:?}", count_paths("you", &graph, &mut memo), permutations(&[1, 2, 3]));
}

// ---------- 15. number tricks ----------
fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }
fn lcm(a: u64, b: u64) -> u64 { a / gcd(a, b) * b } // divide first to avoid overflow

fn numbers() {
    let m = (-7i64).rem_euclid(3); // 2: always non-negative (plain % would give -1); use for wrap-around
    let d = (-7i64).div_euclid(3); // -3
    let p = 2u64.pow(10);
    let ov = 250u8.checked_add(10); // None on overflow
    let sat = 250u8.saturating_add(10); // clamps at the max: 255
    let wrap = 250u8.wrapping_add(10); // wraps around: 4
    let abs = (-5i32).abs();
    let diff = 3u32.abs_diff(10); // distance between unsigned values without underflow
    let bits = 0b1011u32.count_ones();
    let shifted = 1u64 << 40;
    let digits = 12345u64.to_string().len();
    let from_bin = u32::from_str_radix("1010", 2).unwrap(); // parse binary/hex/etc.
    let all_lcm = [4u64, 6, 10].into_iter().fold(1, lcm); // when do several cycles line up?
    let sq = (17f64).sqrt().floor() as u64;
    let max = i64::MAX;
    println!("{m} {d} {p} {ov:?} {sat} {wrap} {abs} {diff} {bits} {shifted} {digits} {from_bin} {all_lcm} {sq} {max}");
}

// ---------- 16. AoC-shaped day ----------
// the shape of a real day: parse once, then part1 and part2 are small functions over the parsed data
const EXAMPLE: &str = "\
3   4
4   3
2   5
1   3
3   9
3   3"; // a trailing `\` skips the newline, so the text starts at "3"

fn parse(input: &str) -> (Vec<i64>, Vec<i64>) {
    input
        .lines()
        .map(|l| {
            let mut it = l.split_whitespace().map(|n| n.parse::<i64>().unwrap());
            (it.next().unwrap(), it.next().unwrap())
        })
        .unzip() // iterator of pairs -> pair of Vecs
}

fn part1(input: &str) -> i64 {
    let (mut a, mut b) = parse(input);
    a.sort();
    b.sort();
    a.iter().zip(&b).map(|(x, y)| (x - y).abs()).sum()
}

fn part2(input: &str) -> i64 {
    let (a, b) = parse(input);
    let mut freq: HashMap<i64, i64> = HashMap::new();
    for x in b { *freq.entry(x).or_default() += 1; }
    a.iter().map(|x| x * freq.get(x).unwrap_or(&0)).sum()
}

fn main() {
    println!("===== A. Warmups, Grammar, Strings, Math =====");
    bindings();
    strings();
    control_flow();
    functions();
    ownership();
    options();
    vecs();
    iterators();
    maps();
    structs();
    numbers();
    grammar();

    println!("\n===== B. Spatial, Image Processing, Cellular Automata, Grids =====");
    enums();
    grids();
    automata();
    image();

    println!("\n===== C. Graphs, Pathfinding, BFS, DFS =====");
    search();
    dfs_topo();

    println!("\n===== D. Dynamic Programming, Memoization, Optimization, Logic =====");
    recursion();
    dp();
    logic();
    solver();

    println!("\n===== E. Bitwise Arithmetic, Virtual Machines, Reverse Engineering =====");
    bits();
    vm();

    println!("\n===== F. Simulation, Input, Scaling =====");
    simulation();
    scaling();
    println!("{} {}", part1(EXAMPLE), part2(EXAMPLE));
}

// ---------- 17. grammar: tokenizer + recursive descent ----------
// step 1: turn text into tokens
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok { Num(i64), Plus, Star, LParen, RParen }

fn tokenize(s: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(&c) = chars.peek() {
        match c {
            ' ' => { chars.next(); }
            '+' => { chars.next(); out.push(Tok::Plus); }
            '*' => { chars.next(); out.push(Tok::Star); }
            '(' => { chars.next(); out.push(Tok::LParen); }
            ')' => { chars.next(); out.push(Tok::RParen); }
            '0'..='9' => { // keep reading digits to build a multi-digit number
                let mut n = 0;
                while let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) { n = n * 10 + d as i64; chars.next(); }
                out.push(Tok::Num(n));
            }
            _ => panic!("bad char {c}"),
        }
    }
    out
}

// step 2: one function per precedence level; the lower function binds tighter
//   expr = term ('+' term)*      term = atom ('*' atom)*      atom = number | '(' expr ')'
struct Parser { toks: Vec<Tok>, pos: usize }
impl Parser {
    fn peek(&self) -> Option<Tok> { self.toks.get(self.pos).copied() }
    fn next(&mut self) -> Option<Tok> { let t = self.peek(); self.pos += 1; t }
    fn expr(&mut self) -> i64 {
        let mut v = self.term();
        while self.peek() == Some(Tok::Plus) { self.next(); v += self.term(); }
        v
    }
    fn term(&mut self) -> i64 {
        let mut v = self.atom();
        while self.peek() == Some(Tok::Star) { self.next(); v *= self.atom(); }
        v
    }
    fn atom(&mut self) -> i64 {
        match self.next() {
            Some(Tok::Num(n)) => n,
            Some(Tok::LParen) => { let v = self.expr(); assert_eq!(self.next(), Some(Tok::RParen)); v }
            t => panic!("unexpected {t:?}"),
        }
    }
}

fn grammar() {
    let toks = tokenize("2 * (3 + 4) + 5");
    let v = Parser { toks: toks.clone(), pos: 0 }.expr(); // 19
    // pull valid `mul(a,b)` calls out of noisy text without a regex crate
    let mul_calls: i64 = "xmul(2,4)%mul(5,5)mul(1,x)"
        .split("mul(")
        .skip(1)
        .filter_map(|chunk| { // any `?` failing inside here just drops this chunk
            let (args, _) = chunk.split_once(')')?;
            let (a, b) = args.split_once(',')?;
            Some(a.parse::<i64>().ok()? * b.parse::<i64>().ok()?)
        })
        .sum(); // 33
    println!("{toks:?} {v} {mul_calls}");
}

// ---------- 18. cellular automata ----------
// store only the live cells, so the board is effectively infinite
fn life_step(alive: &HashSet<(i32, i32)>) -> HashSet<(i32, i32)> {
    let mut counts: HashMap<(i32, i32), u8> = HashMap::new();
    for &(r, c) in alive { // each live cell adds 1 to every neighbor's count
        for dr in -1..=1 {
            for dc in -1..=1 {
                if (dr, dc) != (0, 0) { *counts.entry((r + dr, c + dc)).or_default() += 1; }
            }
        }
    }
    // born with 3 neighbors, survives with 2 or 3
    counts.into_iter().filter(|&(p, n)| n == 3 || (n == 2 && alive.contains(&p))).map(|(p, _)| p).collect()
}

// 1D automaton: (left, self, right) forms a 3-bit index into the rule number's bits
fn rule_1d(cells: &[bool], rule: u8) -> Vec<bool> {
    (0..cells.len()).map(|i| {
        let l = i.checked_sub(1).is_some_and(|j| cells[j]);
        let r = cells.get(i + 1).copied().unwrap_or(false);
        let idx = (l as u8) << 2 | (cells[i] as u8) << 1 | r as u8;
        rule >> idx & 1 == 1
    }).collect()
}

fn automata() {
    let mut glider: HashSet<(i32, i32)> = [(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)].into();
    for _ in 0..4 { glider = life_step(&glider); } // after 4 steps the glider has moved one cell diagonally
    let mut g: Vec<_> = glider.into_iter().collect();
    g.sort();
    let mut row = vec![false; 15];
    row[7] = true;
    for _ in 0..4 {
        println!("{}", row.iter().map(|&b| if b { '#' } else { '.' }).collect::<String>());
        row = rule_1d(&row, 90); // rule 90 draws a Sierpinski triangle
    }
    println!("{g:?}");
}

// ---------- 19. image processing ----------
type Img = Vec<Vec<char>>; // type alias: just a shorter name
fn rotate_cw(g: &Img) -> Img { (0..g[0].len()).map(|c| g.iter().rev().map(|row| row[c]).collect()).collect() } // each column, read bottom-up, becomes a row
fn flip_h(g: &Img) -> Img { g.iter().map(|row| row.iter().rev().copied().collect()).collect() }
fn all_orientations(g: &Img) -> Vec<Img> { // 4 rotations x (flipped or not) = 8 orientations
    let mut out = Vec::new();
    let mut cur = g.clone();
    for _ in 0..4 { out.push(cur.clone()); out.push(flip_h(&cur)); cur = rotate_cw(&cur); }
    out
}
fn show(g: &Img) -> String { g.iter().map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("/") }

// flood fill each same-letter region; perimeter = edges that touch another letter or the border
fn flood_regions(g: &Img) -> Vec<(char, usize, usize)> {
    let (h, w) = (g.len(), g[0].len());
    let mut seen = vec![vec![false; w]; h];
    let mut regions = Vec::new();
    for sr in 0..h {
        for sc in 0..w {
            if seen[sr][sc] { continue; }
            let ch = g[sr][sc];
            let (mut area, mut perim) = (0, 0);
            let mut stack = vec![(sr, sc)]; // a Vec used as a stack = DFS; order doesn't matter for a fill
            seen[sr][sc] = true;
            while let Some((r, c)) = stack.pop() {
                area += 1;
                for (dr, dc) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let (nr, nc) = (r as i32 + dr, c as i32 + dc); // signed math, then bounds check
                    if nr < 0 || nc < 0 || nr >= h as i32 || nc >= w as i32 || g[nr as usize][nc as usize] != ch {
                        perim += 1;
                    } else if !seen[nr as usize][nc as usize] {
                        seen[nr as usize][nc as usize] = true; // mark when pushed, not when popped
                        stack.push((nr as usize, nc as usize));
                    }
                }
            }
            regions.push((ch, area, perim));
        }
    }
    regions
}

fn image() {
    let g: Img = ["AB", "CD"].iter().map(|r| r.chars().collect()).collect();
    let orients: Vec<String> = all_orientations(&g).iter().map(show).collect();
    let unique: HashSet<&String> = orients.iter().collect();
    let farm: Img = ["AAB", "ABB", "CCB"].iter().map(|r| r.chars().collect()).collect();
    let price: usize = flood_regions(&farm).iter().map(|(_, a, p)| a * p).sum();
    let text: Img = ["#..", "###", "#.."].iter().map(|r| r.chars().collect()).collect();
    let rot = show(&rotate_cw(&text));
    println!("{} {orients:?} {} {:?} {price} {rot}", show(&rotate_cw(&g)), unique.len(), flood_regions(&farm));
}

// ---------- 20. DFS, topo sort, union-find, all paths ----------
// iterative DFS with an explicit stack (no recursion depth limit)
fn dfs_order(adj: &HashMap<u32, Vec<u32>>, start: u32) -> Vec<u32> {
    let mut seen = HashSet::new();
    let mut order = Vec::new();
    let mut stack = vec![start];
    while let Some(u) = stack.pop() {
        if !seen.insert(u) { continue; } // insert returns false if already visited
        order.push(u);
        for &v in adj.get(&u).into_iter().flatten().rev() { stack.push(v); } // rev so the first neighbor pops first
    }
    order
}

// Kahn's algorithm: repeatedly take nodes with no remaining incoming edges
fn topo_sort(adj: &BTreeMap<char, Vec<char>>) -> Option<Vec<char>> {
    let mut indeg: BTreeMap<char, usize> = adj.keys().map(|&k| (k, 0)).collect(); // BTreeMap = sorted keys, stable output
    for vs in adj.values() { for &v in vs { *indeg.entry(v).or_default() += 1; } }
    let mut ready: VecDeque<char> = indeg.iter().filter(|&(_, &d)| d == 0).map(|(&k, _)| k).collect();
    let mut out = Vec::new();
    while let Some(u) = ready.pop_front() {
        out.push(u);
        for &v in adj.get(&u).into_iter().flatten() {
            let d = indeg.get_mut(&v).unwrap();
            *d -= 1;
            if *d == 0 { ready.push_back(v); }
        }
    }
    (out.len() == indeg.len()).then_some(out) // nodes left over mean there's a cycle -> None
}

// union-find: count connected groups
fn components(n: usize, edges: &[(usize, usize)]) -> usize {
    // find follows parents to the root and flattens the path along the way
    fn find(p: &mut Vec<usize>, x: usize) -> usize { if p[x] != x { p[x] = find(p, p[x]); } p[x] }
    let mut parent: Vec<usize> = (0..n).collect(); // everyone starts as their own root
    for &(a, b) in edges {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        parent[ra] = rb; // join the two groups
    }
    (0..n).filter(|&x| find(&mut parent, x) == x).count() // number of roots = number of groups
}

// backtracking: push, recurse, pop. The 'a lifetime says the &strs in path come from adj
fn all_paths_dfs<'a>(adj: &HashMap<&'a str, Vec<&'a str>>, node: &'a str, end: &str, path: &mut Vec<&'a str>, out: &mut Vec<String>) {
    if node == end { out.push(path.join(",")); return; }
    for &n in adj.get(node).into_iter().flatten() {
        if path.contains(&n) { continue; } // don't revisit a node already on this path
        path.push(n);
        all_paths_dfs(adj, n, end, path, out);
        path.pop(); // undo before trying the next neighbor
    }
}

fn dfs_topo() {
    let adj = HashMap::from([(1, vec![2, 3]), (2, vec![4]), (3, vec![4]), (4, vec![])]);
    let deps = BTreeMap::from([('C', vec!['A', 'F']), ('A', vec!['B', 'D']), ('B', vec!['E']), ('D', vec!['E']), ('F', vec!['E'])]);
    let cyclic = BTreeMap::from([('X', vec!['Y']), ('Y', vec!['X'])]);
    let g = HashMap::from([("start", vec!["a", "b"]), ("a", vec!["b", "end"]), ("b", vec!["end"])]);
    let mut paths = Vec::new();
    all_paths_dfs(&g, "start", "end", &mut vec!["start"], &mut paths);
    println!("{:?} {:?} {:?} {} {paths:?}", dfs_order(&adj, 1), topo_sort(&deps), topo_sort(&cyclic), components(6, &[(0, 1), (1, 2), (3, 4)]));
}

// ---------- 21. dynamic programming ----------
// bottom-up DP: fill a table where each entry is built from earlier entries
fn ways_to_make(target: usize, coins: &[usize]) -> u64 {
    let mut dp = vec![0u64; target + 1]; // dp[t] = number of ways to make t
    dp[0] = 1;
    for &c in coins { for t in c..=target { dp[t] += dp[t - c]; } } // coins in the outer loop = combinations, not orderings
    dp[target]
}

fn knapsack(cap: usize, items: &[(usize, u64)]) -> u64 {
    let mut dp = vec![0u64; cap + 1]; // dp[c] = best value using capacity c
    for &(w, v) in items { for c in (w..=cap).rev() { dp[c] = dp[c].max(dp[c - w] + v); } } // loop backwards so each item is used at most once
    dp[cap]
}

// longest common subsequence: 2D table over prefixes of a and b
fn lcs(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut dp = vec![vec![0; b.len() + 1]; a.len() + 1]; // the +1 row/column handles empty prefixes
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            dp[i][j] = if a[i - 1] == b[j - 1] { dp[i - 1][j - 1] + 1 } else { dp[i - 1][j].max(dp[i][j - 1]) };
        }
    }
    dp[a.len()][b.len()]
}

// cheapest path from top-left to bottom-right moving only right or down
fn min_path_sum(grid: &[Vec<u32>]) -> u32 {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dp = vec![vec![u32::MAX; w]; h];
    for r in 0..h {
        for c in 0..w {
            let best_prev = match (r, c) { // matching on a tuple handles the edge cases cleanly
                (0, 0) => 0,
                (0, _) => dp[r][c - 1],
                (_, 0) => dp[r - 1][c],
                _ => dp[r - 1][c].min(dp[r][c - 1]),
            };
            dp[r][c] = best_prev + grid[r][c];
        }
    }
    dp[h - 1][w - 1]
}

// top-down DP: recursion plus a memo keyed on the remaining string
fn arrangements(pattern: &str, pieces: &[&str], memo: &mut HashMap<String, u64>) -> u64 {
    if pattern.is_empty() { return 1; } // one way to build "": use nothing
    if let Some(&v) = memo.get(pattern) { return v; }
    let n = pieces.iter().filter_map(|t| pattern.strip_prefix(t)).map(|rest| arrangements(rest, pieces, memo)).sum();
    memo.insert(pattern.to_string(), n);
    n
}

fn dp() {
    let grid = vec![vec![1, 3, 1], vec![1, 5, 1], vec![4, 2, 1]];
    let mut memo = HashMap::new();
    println!(
        "{} {} {} {} {}",
        ways_to_make(100, &[1, 5, 10, 25]),
        knapsack(10, &[(5, 10), (4, 40), (6, 30), (3, 50)]),
        lcs("ABCBDAB", "BDCABA"),
        min_path_sum(&grid),
        arrangements("abcab", &["a", "ab", "b", "c", "bc", "ca"], &mut memo),
    );
}

// ---------- 22. optimization & logic ----------
// binary search on the answer: smallest x where pred(x) is true (pred must go false...false, true...true)
fn first_true(mut lo: u64, mut hi: u64, pred: impl Fn(u64) -> bool) -> u64 {
    while lo < hi {
        let mid = lo + (hi - lo) / 2; // written this way so lo + hi can't overflow
        if pred(mid) { hi = mid; } else { lo = mid + 1; }
    }
    lo
}

// solve a*x + b*y = target exactly with Cramer's rule; None if there's no whole-number answer
fn solve_2x2(a: [i64; 2], b: [i64; 2], target: [i64; 2]) -> Option<(i64, i64)> {
    let det = a[0] * b[1] - a[1] * b[0];
    if det == 0 { return None; } // parallel lines: no unique solution
    let x = target[0] * b[1] - target[1] * b[0];
    let y = a[0] * target[1] - a[1] * target[0];
    (x % det == 0 && y % det == 0).then(|| (x / det, y / det))
}

// constraint elimination: lock in whatever has one option left, remove it from the rest, repeat
fn assign_unique(mut options: Vec<(&str, HashSet<u32>)>) -> Vec<(String, u32)> {
    let mut fixed = Vec::new();
    while let Some(i) = options.iter().position(|(_, s)| s.len() == 1) {
        let (name, set) = options.remove(i);
        let v = *set.iter().next().unwrap();
        for (_, s) in options.iter_mut() { s.remove(&v); }
        fixed.push((name.to_string(), v));
    }
    fixed.sort();
    fixed
}

fn logic() {
    let first_square_over = first_true(0, 1 << 32, |x| x * x > 1_000_000_007);
    let solved = solve_2x2([3, 1], [1, 2], [10, 10]); // 3a+b=10, a+2b=10 → (2, 4)
    // brute force is fine when the search space is small: try every (a, b), keep the best
    let best = (0..=10).flat_map(|a| (0..=10).map(move |b| (a, b))).filter(|&(a, b)| 2 * a + 3 * b <= 20).max_by_key(|&(a, b)| 5 * a + 8 * b);
    let opts = vec![("row", HashSet::from([1, 2])), ("seat", HashSet::from([2])), ("zone", HashSet::from([1, 2, 3]))];
    println!("{first_square_over} {solved:?} {best:?} {:?}", assign_unique(opts));
}

// ---------- 23. bitwise ----------
fn bits() {
    let mask_set = |n: u64, i: u32| n | 1 << i; // turn bit i on
    let mask_clear = |n: u64, i: u32| n & !(1 << i); // turn bit i off (`!` is bitwise NOT for integers)
    let is_set = |n: u64, i: u32| n >> i & 1 == 1;
    let toggled = 0b1010u8 ^ 0b1111; // XOR flips bits
    let lowest = 0b10100u32.trailing_zeros(); // position of the lowest set bit
    let lowbit = 12i32 & -12; // value of the lowest set bit
    let width = 64 - 37u64.leading_zeros(); // number of bits needed to write 37
    // every subset of n items: count from 0 to 2^n - 1 and read the bits
    let subsets: Vec<Vec<char>> = (0u32..1 << 3).map(|m| "abc".chars().enumerate().filter(|&(i, _)| m >> i & 1 == 1).map(|(_, c)| c).collect()).collect();
    let mut sub = 0b1011u32; // every submask of a mask, from largest down to 0
    let mut submasks = vec![];
    loop { submasks.push(sub); if sub == 0 { break; } sub = (sub - 1) & 0b1011; }
    let bin = format!("{:08b} {:x} {:o} {:#06x}", 37, 255, 8, 255); // binary, hex, octal, 0x-prefixed
    // apply a mask like "X1XX0X": 1 forces a bit on, 0 forces it off, X leaves it alone
    let overwrite = |mask: &str, val: u64| mask.chars().rev().enumerate().fold(val, |v, (i, c)| match c {
        '1' => v | 1 << i,
        '0' => v & !(1 << i),
        _ => v,
    });
    let gray = |n: u32| n ^ n >> 1; // Gray code: consecutive values differ by one bit
    let popsum: u32 = (0..16u32).map(u32::count_ones).sum(); // pass a method as a function
    println!("{} {} {} {toggled:04b} {lowest} {lowbit} {width} {subsets:?} {submasks:?} {bin} {} {:?} {popsum}",
        mask_set(0, 3), mask_clear(15, 0), is_set(5, 2), overwrite("X1XX0X", 11), (0..4).map(gray).collect::<Vec<_>>());
}

// ---------- 24. virtual machine ----------
#[derive(Debug, Clone, Copy)]
enum Op { Set(usize, i64), Add(usize, usize), Mul(usize, i64), Jnz(usize, i64), Out(usize) }

fn parse_op(line: &str) -> Op {
    let reg = |s: &str| (s.as_bytes()[0] - b'a') as usize; // register 'a'..'d' -> index 0..3
    let p: Vec<&str> = line.split_whitespace().collect();
    match p[..] {
        ["set", r, n] => Op::Set(reg(r), n.parse().unwrap()),
        ["add", r, s] => Op::Add(reg(r), reg(s)),
        ["mul", r, n] => Op::Mul(reg(r), n.parse().unwrap()),
        ["jnz", r, n] => Op::Jnz(reg(r), n.parse().unwrap()), // jump if not zero
        ["out", r] => Op::Out(reg(r)),
        _ => panic!("bad op {line}"),
    }
}

struct Vm { regs: [i64; 4], ip: i64, out: Vec<i64>, steps: usize } // ip = instruction pointer
impl Vm {
    fn run(&mut self, prog: &[Op], limit: usize) {
        // halt when ip goes negative or past the end; try_from rejects negatives, get rejects too-large
        while let Some(&op) = usize::try_from(self.ip).ok().and_then(|i| prog.get(i)) {
            self.steps += 1;
            if self.steps > limit { break; } // step limit guards against infinite loops
            match op {
                Op::Set(r, n) => self.regs[r] = n,
                Op::Add(r, s) => self.regs[r] += self.regs[s],
                Op::Mul(r, n) => self.regs[r] *= n,
                Op::Jnz(r, off) if self.regs[r] != 0 => { self.ip += off; continue; } // jumped, so skip the ip += 1
                Op::Jnz(..) => {}
                Op::Out(r) => self.out.push(self.regs[r]),
            }
            self.ip += 1;
        }
    }
}

fn vm() {
    let src = "set a 5\nset b 0\nset c -1\nadd b a\nadd a c\nout b\njnz a -3\nmul b 2\nout b";
    let prog: Vec<Op> = src.lines().map(parse_op).collect();
    let mut m = Vm { regs: [0; 4], ip: 0, out: vec![], steps: 0 };
    m.run(&prog, 10_000);
    // infinite-loop detection: stop the first time an ip repeats
    // (safe here because this program never changes registers inside the loop)
    let looping = [Op::Set(0, 1), Op::Jnz(0, 0)];
    let mut seen_ip = HashSet::new();
    let mut ip = 0i64;
    while seen_ip.insert(ip) { ip += match looping[ip as usize] { Op::Jnz(_, off) => off, _ => 1 }; }
    // reverse engineering starts with printing the program in a readable form
    let disasm: Vec<String> = prog.iter().enumerate().map(|(i, op)| format!("{i:02}: {op:?}")).collect();
    println!("{:?} {:?} {} loop@{ip}\n{}", m.regs, m.out, m.steps, disasm.join("\n"));
}

// ---------- 25. simulation & input ----------
// inputs often come in sections separated by blank lines
fn parse_blocks(input: &str) -> Vec<Vec<&str>> { input.split("\n\n").map(|b| b.lines().collect()).collect() }

// grab every integer (including negatives) from a line, whatever the surrounding text
fn ints(s: &str) -> Vec<i64> {
    s.split(|c: char| !c.is_ascii_digit() && c != '-').filter_map(|t| t.parse().ok()).collect()
}

fn simulation() {
    let input = "p=0,4 v=3,-3\np=6,3 v=-1,-3\n\nmove 1 from 2 to 1\nmove 3 from 1 to 3";
    let blocks = parse_blocks(input);
    let (w, h) = (11i64, 7i64);
    let robots: Vec<[i64; 4]> = blocks[0].iter().map(|l| ints(l).try_into().unwrap()).collect(); // Vec -> fixed array
    // jump straight to step 100 instead of looping: position + velocity * t, wrapped with rem_euclid
    let after: Vec<(i64, i64)> = robots.iter().map(|&[x, y, vx, vy]| ((x + vx * 100).rem_euclid(w), (y + vy * 100).rem_euclid(h))).collect();
    let moves: Vec<(usize, usize, usize)> = blocks[1].iter().map(|l| { let n = ints(l); (n[0] as usize, n[1] as usize, n[2] as usize) }).collect();
    let mut stacks = vec![vec!['Z', 'N'], vec!['M', 'C', 'D'], vec!['P']]; // top of each stack = end of the Vec
    for &(n, from, to) in &moves {
        let at = stacks[from - 1].len() - n;
        let crates: Vec<char> = stacks[from - 1].drain(at..).rev().collect(); // drain removes and yields; rev = one at a time
        stacks[to - 1].extend(crates);
    }
    let tops: String = stacks.iter().filter_map(|s| s.last()).collect();
    // event queue: always process the earliest event next
    let mut events = BinaryHeap::from([Reverse((5u32, "b")), Reverse((1, "a")), Reverse((3, "c"))]);
    let mut timeline = vec![];
    while let Some(Reverse((t, e))) = events.pop() { timeline.push(format!("t{t}:{e}")); }
    println!("{robots:?} {after:?} {moves:?} {tops} {timeline:?} {:?}", ints("x=-12, y=7..30"));
}

// ---------- 26. scaling: cycle detection, counting, intervals, area ----------
fn step_state(s: u64) -> u64 { (s * s + 7) % 1_000 }

// "after a billion steps": find where the states start repeating, then skip ahead with %
fn nth_with_cycle(start: u64, n: u64) -> u64 {
    let mut seen: HashMap<u64, u64> = HashMap::new(); // state -> first step it appeared
    let mut history = vec![];
    let mut s = start;
    for i in 0.. {
        if i == n { return s; }
        if let Some(&first) = seen.get(&s) {
            let len = i - first; // the cycle starts at `first` and repeats every `len` steps
            return history[(first + (n - first) % len) as usize];
        }
        seen.insert(s, i);
        history.push(s);
        s = step_state(s);
    }
    unreachable!()
}

// when the count explodes, track how many of each value there are instead of every item
fn split_counts(start: &[u64], times: usize) -> u64 {
    let mut counts: HashMap<u64, u64> = HashMap::new();
    for &s in start { *counts.entry(s).or_default() += 1; }
    for _ in 0..times {
        let mut next = HashMap::new();
        for (s, n) in counts { // each distinct value is processed once, however many copies there are
            let digits = s.to_string();
            let kids = if s == 0 {
                vec![1]
            } else if digits.len() % 2 == 0 {
                let (a, b) = digits.split_at(digits.len() / 2);
                vec![a.parse().unwrap(), b.parse().unwrap()]
            } else {
                vec![s * 3]
            };
            for k in kids { *next.entry(k).or_default() += n; }
        }
        counts = next;
    }
    counts.values().sum()
}

// combine overlapping or touching ranges; sort by start first
fn merge_ranges(mut rs: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    rs.sort();
    let mut out: Vec<(u64, u64)> = vec![];
    for (lo, hi) in rs {
        match out.last_mut() { // last_mut lets us extend the previous range in place
            Some(last) if lo <= last.1 + 1 => last.1 = last.1.max(hi),
            _ => out.push((lo, hi)),
        }
    }
    out
}

// area of a polygon from its corners, listed in order
fn shoelace_area(pts: &[(i64, i64)]) -> i64 {
    let twice: i64 = pts.iter().zip(pts.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum(); // cycle().skip(1) pairs each point with the next, wrapping around
    twice.abs() / 2
}

fn scaling() {
    let merged = merge_ranges(vec![(10, 14), (3, 5), (12, 18), (16, 20), (6, 7)]);
    let covered: u64 = merged.iter().map(|(a, b)| b - a + 1).sum();
    println!(
        "{} {} {merged:?} {covered} {}",
        nth_with_cycle(3, 1_000_000_000),
        split_counts(&[125, 17], 60),
        shoelace_area(&[(0, 0), (4, 0), (4, 3), (0, 3)]),
    );
}

// ---------- 27. solvers ----------
// four ways to solve "find the numbers that satisfy these equations":
//   a. exact linear system (Gaussian elimination over fractions)  "where do these lines/rays meet?"
//   b. xor system over bits (GF(2) elimination)                   "which switches flip these lights?"
//   c. integer optimization with a library (good_lp, like PuLP)   "fewest presses to hit these totals"
//   d. hand-rolled backtracking with pruning                      "fill the board so no rule breaks"

// --- a. exact fractions, so 1/3 never turns into 0.33333 ---
#[derive(Debug, Clone, Copy, PartialEq)]
struct Frac { n: i128, d: i128 } // i128 leaves headroom: elimination multiplies big numbers together

impl Frac {
    fn new(n: i128, d: i128) -> Frac {
        fn g(a: i128, b: i128) -> i128 { if b == 0 { a.abs() } else { g(b, a % b) } }
        let k = g(n, d).max(1) * d.signum(); // reduce, and keep the sign on the numerator
        Frac { n: n / k, d: d / k }
    }
    fn int(n: i128) -> Frac { Frac { n, d: 1 } }
    fn is_zero(self) -> bool { self.n == 0 }
    fn sub(self, o: Frac) -> Frac { Frac::new(self.n * o.d - o.n * self.d, self.d * o.d) }
    fn mul(self, o: Frac) -> Frac { Frac::new(self.n * o.n, self.d * o.d) }
    fn div(self, o: Frac) -> Frac { Frac::new(self.n * o.d, self.d * o.n) }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.d == 1 { write!(f, "{}", self.n) } else { write!(f, "{}/{}", self.n, self.d) }
    }
}

// solve A·x = b, where each row is [a1, a2, ..., an, b]; None if there's no single answer
fn gauss(mut m: Vec<Vec<Frac>>) -> Option<Vec<Frac>> {
    let n = m.len();
    for col in 0..n {
        let pivot = (col..n).find(|&r| !m[r][col].is_zero())?; // a row with a nonzero entry in this column
        m.swap(col, pivot);
        let p = m[col][col];
        for x in m[col].iter_mut() { *x = x.div(p); } // scale so the pivot becomes 1
        for r in 0..n { // clear this column from every other row
            if r == col || m[r][col].is_zero() { continue; }
            let factor = m[r][col];
            let pivot_row = m[col].clone(); // clone ends the borrow so m[r] can be mutated
            for (x, &pv) in m[r].iter_mut().zip(&pivot_row) { *x = x.sub(factor.mul(pv)); }
        }
    }
    Some(m.into_iter().map(|row| row[n]).collect()) // each row now reads x_i = value
}

fn rows(data: &[&[i128]]) -> Vec<Vec<Frac>> { data.iter().map(|r| r.iter().map(|&v| Frac::int(v)).collect()).collect() }

// --- b. xor systems: each button is a bitmask of the lights it toggles ---
// pressing a button twice cancels out, so each button is pressed 0 or 1 times
fn xor_min_presses(buttons: &[u64], target: u64, lights: usize) -> Option<u32> {
    // one row per light; bit j of the row = "button j touches this light", plus the target bit
    let n = buttons.len();
    let mut m: Vec<(u64, bool)> = (0..lights).map(|l| {
        let row = (0..n).filter(|&j| buttons[j] >> l & 1 == 1).fold(0u64, |acc, j| acc | 1 << j);
        (row, target >> l & 1 == 1)
    }).collect();
    let mut pivots = vec![]; // (row index, button column)
    let mut r = 0;
    for col in 0..n {
        let Some(p) = (r..m.len()).find(|&i| m[i].0 >> col & 1 == 1) else { continue }; // no pivot = free button
        m.swap(r, p);
        for i in 0..m.len() {
            if i != r && m[i].0 >> col & 1 == 1 { m[i].0 ^= m[r].0; m[i].1 ^= m[r].1; } // xor is both + and - here
        }
        pivots.push((r, col));
        r += 1;
    }
    if m[r..].iter().any(|&(row, b)| row == 0 && b) { return None; } // 0 = 1: impossible
    let free: Vec<usize> = (0..n).filter(|c| !pivots.iter().any(|&(_, pc)| pc == *c)).collect();
    // try every setting of the free buttons; the pivot buttons are then forced
    (0u64..1 << free.len()).map(|choice| {
        let mut x = 0u64;
        for (k, &f) in free.iter().enumerate() { if choice >> k & 1 == 1 { x |= 1 << f; } }
        for &(row, col) in pivots.iter().rev() {
            let others = (m[row].0 & !(1 << col) & x).count_ones() % 2 == 1;
            if m[row].1 ^ others { x |= 1 << col; }
        }
        x.count_ones()
    }).min()
}

// --- c. integer linear programming via good_lp (pure-Rust microlp backend) ---
// minimize total presses so that each counter i ends exactly at targets[i]
fn ilp_min_presses(buttons: &[Vec<usize>], targets: &[i32]) -> Option<i64> {
    use good_lp::{constraint, microlp, variable, variables, Expression, Solution, SolverModel};
    let mut vars = variables!();
    let presses: Vec<_> = buttons.iter().map(|_| vars.add(variable().integer().min(0))).collect(); // one unknown per button
    let total: Expression = presses.iter().sum();
    let mut model = vars.minimise(total.clone()).using(microlp);
    for (i, &t) in targets.iter().enumerate() {
        let hits: Expression = buttons.iter().zip(&presses).filter(|(b, _)| b.contains(&i)).map(|(_, &p)| p).sum();
        model = model.with(constraint!(hits == t)); // counter i gets +1 from each press of a button that touches it
    }
    let solution = model.solve().ok()?; // Err when the constraints can't all be met
    Some(solution.eval(&total).round() as i64) // solvers work in f64, so round back to an integer
}

// --- d. backtracking: place one piece at a time, undo when a rule breaks ---
fn count_queens(n: usize) -> u32 {
    fn place(row: usize, n: usize, cols: u32, diag1: u32, diag2: u32) -> u32 {
        if row == n { return 1; }
        (0..n).filter(|&c| cols >> c & 1 == 0 && diag1 >> (row + c) & 1 == 0 && diag2 >> (row + n - c) & 1 == 0) // prune early
            .map(|c| place(row + 1, n, cols | 1 << c, diag1 | 1 << (row + c), diag2 | 1 << (row + n - c)))
            .sum() // passing new masks by value means there's nothing to undo
    }
    place(0, n, 0, 0, 0)
}

fn solver() {
    // 2x + y - z = 8 · -3x - y + 2z = -11 · -2x + y + 2z = -3   →  x=2, y=3, z=-1
    let three = gauss(rows(&[&[2, 1, -1, 8], &[-3, -1, 2, -11], &[-2, 1, 2, -3]])).unwrap();
    let halves = gauss(rows(&[&[2, 0, 1], &[0, 3, 1]])).unwrap(); // 2x = 1, 3y = 1  →  1/2, 1/3
    let parallel = gauss(rows(&[&[1, 1, 2], &[2, 2, 5]])); // no solution → None
    // lights: buttons toggle {0,2}, {1,2}, {0,1}, {2}; turn on lights 0 and 1 only (0b011)
    let lights = xor_min_presses(&[0b101, 0b110, 0b011, 0b100], 0b011, 3);
    let no_way = xor_min_presses(&[0b011], 0b001, 2);
    let counters = ilp_min_presses(&[vec![0, 1], vec![1, 2], vec![0], vec![2]], &[3, 5, 4]);
    let infeasible = ilp_min_presses(&[vec![0, 1]], &[1, 2]);
    let fmt_all = |xs: &[Frac]| xs.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    println!("[{}] [{}] {parallel:?} {lights:?} {no_way:?} {counters:?} {infeasible:?} {}",
        fmt_all(&three), fmt_all(&halves), count_queens(8));
}

#[cfg(test)] // only compiled for `cargo test`
mod tests {
    use super::*; // bring the parent module's functions into scope
    #[test] fn p1() { assert_eq!(part1(EXAMPLE), 11); }
    #[test] fn p2() { assert_eq!(part2(EXAMPLE), 31); }
    #[test] #[should_panic] fn bad() { parse_instr("wat"); } // passes only if it panics
    #[test] fn solvers() {
        assert_eq!(gauss(rows(&[&[2, 1, -1, 8], &[-3, -1, 2, -11], &[-2, 1, 2, -3]])), Some(vec![Frac::int(2), Frac::int(3), Frac::int(-1)]));
        assert_eq!(xor_min_presses(&[0b101, 0b110, 0b011, 0b100], 0b011, 3), Some(1));
        assert_eq!(ilp_min_presses(&[vec![0, 1], vec![1, 2], vec![0], vec![2]], &[3, 5, 4]), Some(7));
        assert_eq!(count_queens(8), 92);
    }
}
