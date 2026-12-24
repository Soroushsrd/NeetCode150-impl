# Arrays & Hashing 2: Patterns

Read [01_foundations.md](01_foundations.md) first. This file covers the other six problems in the category.
Each section stands alone, so read only the one you need.

| Problem | Section |
|---|---|
| Group Anagrams | 1 |
| Top K Frequent Elements | 2 |
| Encode and Decode Strings | 3 |
| Product of Array Except Self | 4 |
| Valid Sudoku | 5 |
| Longest Consecutive Sequence | 6 |

---

## 1. Grouping by a shared key

**Spot it:** "group", "categorize", "put together the items that are alike".

Don't compare items with each other. Give each item a **key** such that:

- items in the same group always get the same key
- items in different groups never do

Then use a map from key to list of items.

### Worked example: group words with the same first letter and length

```rust
use std::collections::HashMap;

fn group(words: &[&str]) -> HashMap<(char, usize), Vec<String>> {
    let mut groups: HashMap<(char, usize), Vec<String>> = HashMap::new();
    for word in words {
        if let Some(first) = word.chars().next() {
            groups
                .entry((first, word.len()))
                .or_default()
                .push(word.to_string());
        }
    }
    groups
}

let g = group(&["cat", "cow", "dog"]);
assert_eq!(g[&('c', 3)], vec!["cat", "cow"]);
```

The hard part is choosing the key. Ask: **"What stays identical for every member of a group, no matter how it was shuffled?"** Turning each item into one standard form is called a **canonical form**.

Rust keys can be a `String`, a tuple, a `Vec<u8>`, or a fixed array such as `[u8; 26]`. To get only the lists, use `groups.into_values().collect()`.

**Cost:** n items times the cost of making one key.

---

## 2. Top K, and buckets

**Spot it:** "k most", "k largest", "k closest".

Say each item has a score. There are three ways to get the best k:

| Approach | Time | Idea |
|---|---|---|
| Sort everything by score | O(n log n) | simplest, a good first answer |
| Heap of size k | O(n log k) | keep the best k, evict the worst |
| Buckets | O(n) | use the score as an **array index** |

A heap is a structure that gives you its largest (or smallest) item quickly. It gets its own category later, so you can skip it for now.

**Buckets work when scores are whole numbers with a small known maximum.** Walking the buckets in order gives sorted order without sorting.

### Worked example: names ordered by age, oldest first

```rust
fn oldest_first(people: &[(&str, usize)]) -> Vec<String> {
    let mut by_age: Vec<Vec<String>> = vec![Vec::new(); 121]; // ages 0..=120
    for &(name, age) in people {
        by_age[age].push(name.to_string());
    }
    by_age.into_iter().rev().flatten().collect()
}

assert_eq!(oldest_first(&[("Al", 30), ("Bo", 71), ("Cy", 30)]), ["Bo", "Al", "Cy"]);
```

Each bucket is a list because several items can share a score.

**For your problem:** what is the score? In an array of length n, what is the largest score possible? Remember that scores up to n need n + 1 buckets. `.take(k)` stops an iterator early.

---

## 3. Encoding: marking where things end

**Spot it:** pack several values into one string, then unpack them exactly.

The obvious idea is a separator such as `,`. It breaks when the data contains the separator:

```text
["a,b", "c"] -> "a,b,c" -> ["a", "b", "c"]    wrong
```

A rarer separator only hides the bug, because the input may contain any character.

**The reliable trick is a length prefix.** Say how long each piece is before the piece itself, so the reader never has to search inside the data. Network protocols do this too: HTTP's `Content-Length` header is one example.

### Worked example: read one length-prefixed record from bytes

Here the first byte is the length:

```rust
fn read_record(buf: &[u8], start: usize) -> (&[u8], usize) {
    let len = buf[start] as usize;
    let begin = start + 1;
    let end = begin + len;
    (&buf[begin..end], end) // the record, and where the next one starts
}

let buf = [2, b'h', b'i', 3, b'y', b'o', b'u'];
let (first, next) = read_record(&buf, 0);
assert_eq!(first, b"hi");
let (second, _) = read_record(&buf, next);
assert_eq!(second, b"you");
```

**For your problem:** a length can have several digits, so how will the reader know where the number stops and the data begins?

Helpful in Rust: `s.len()` is a byte length, and slicing `&s[a..b]` also uses bytes, so the two agree. `"12".parse::<usize>()` reads a number.

Test with an empty list, an empty string, and strings that contain digits and your marker.

---

## 4. Prefix and suffix passes

**Spot it:** for every index, you need something about **everything to its left** and/or **everything to its right**.

Recomputing that for each index is O(n²). Instead, carry a running result:

- a left-to-right pass gives each index a summary of what came before
- a right-to-left pass gives each index a summary of what comes after
- combine the two

### Worked example: which positions have a taller building on both sides?

```rust
fn hidden(heights: &[i32]) -> Vec<bool> {
    let n = heights.len();

    let mut left_max = vec![i32::MIN; n]; // tallest strictly before i
    let mut running = i32::MIN;
    for i in 0..n {
        left_max[i] = running;            // store first
        running = running.max(heights[i]); // then include i
    }

    let mut result = vec![false; n];
    let mut running = i32::MIN;           // tallest strictly after i
    for i in (0..n).rev() {
        result[i] = left_max[i] > heights[i] && running > heights[i];
        running = running.max(heights[i]);
    }
    result
}

assert_eq!(hidden(&[5, 2, 7, 1, 3]), [false, true, false, true, false]);
```

Two details carry over to every problem of this kind:

- **Store, then update.** This keeps element `i` out of its own summary.
- **Start with the neutral value**, the one that changes nothing: 0 for sums, 1 for products, the minimum value for max.

The second pass needs one running variable, not a second array. That is the usual space saving.

---

## 5. Grids and block indexes

**Spot it:** a 2D board with rules about rows, columns or boxes.

This is the "seen" set from file 1, with **one set per region**. Every cell belongs to one row, one column and one box, so one pass over the board can check all three.

The only new part is finding a cell's box. **Integer division** groups neighbouring indexes:

```text
index:      0 1 2 3
index / 2:  0 0 1 1
```

### Worked example: number the 2x2 boxes of a 4x4 board

```rust
fn box_index(row: usize, col: usize) -> usize {
    let box_size = 2;
    let boxes_per_row = 2;
    (row / box_size) * boxes_per_row + col / box_size
}

assert_eq!(box_index(0, 3), 1);
assert_eq!(box_index(2, 1), 2);
assert_eq!(box_index(3, 3), 3);
```

```text
0 0 | 1 1
0 0 | 1 1
----+----
2 2 | 3 3
2 2 | 3 3
```

`row * width + col` is the standard way to flatten 2D coordinates into one number. You will reuse it in graph problems.

In Rust, `vec![HashSet::new(); 9]` makes nine separate sets. Read the statement carefully: is the board required to be solvable, or only free of conflicts so far? And what should empty cells do?

---

## 6. Chains: only start at the beginning

**Spot it:** the longest run or chain, in unsorted data, in O(n).

Put everything in a hash table so that "does the next link exist?" is O(1). Walking from **every** element is still O(n²), because you walk the same chain again from its middle.

**The trick is to start walking only from an element that has nothing before it.** Each chain is then walked once.

### Worked example: longest trip from shuffled train tickets

Each ticket is `(from, to)`. Assume no loops, and at most one ticket into and out of each city.

```rust
use std::collections::{HashMap, HashSet};

fn longest_trip(tickets: &[(&str, &str)]) -> usize {
    let next: HashMap<&str, &str> = tickets.iter().copied().collect();
    let arrivals: HashSet<&str> = tickets.iter().map(|t| t.1).collect();

    let mut best = 0;
    for &start in next.keys() {
        if arrivals.contains(start) {
            continue; // mid-trip, not a beginning
        }
        let mut city = start;
        let mut length = 0;
        while let Some(&to) = next.get(city) {
            city = to;
            length += 1;
        }
        best = best.max(length);
    }
    best
}

assert_eq!(longest_trip(&[("B", "C"), ("X", "Y"), ("A", "B")]), 2);
```

**Why a loop inside a loop is still O(n):** the inner loop visits each ticket at most once **in total**, not once per outer step. Count the total work, not the nesting. Interviewers often ask about this.

**For your problem:** what is the "next link" of a number? How do you check that a number is the beginning of its run? Loop over the set rather than the original array, or repeated values will make you walk the same run many times.
