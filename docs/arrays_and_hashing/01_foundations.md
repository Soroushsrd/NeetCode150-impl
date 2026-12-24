# Arrays & Hashing 1: Foundations

Read this before **Contains Duplicate**, **Valid Anagram** and **Two Sum**.
The examples use other problems on purpose, so nothing here is a copy-paste answer.

## 1. Big-O: how we measure "fast"

Big-O says how the work grows as the input size `n` grows. Constants are dropped.

| Name | Meaning | Typical cause |
|---|---|---|
| O(1) | same work at any size | index an array, look up a hash map |
| O(n) | double the input, double the work | one loop |
| O(n log n) | slightly worse than O(n) | sorting |
| O(n²) | double the input, 4x the work | a loop inside a loop |

Two loops **one after the other** are O(n) + O(n) = O(n).
Two loops **nested** over the same input are O(n) * O(n) = O(n²).

Watch for hidden loops: `vec.contains(&x)` scans the whole vector, so calling it inside a loop is O(n²).

**Space complexity** is the same idea for extra memory. A set holding every element is O(n) space.

### Use the constraints as a hint

A rough guide is 100 million simple steps per second.

| Largest `n` | What usually passes |
|---|---|
| 1,000 | O(n²) |
| 100,000 | O(n log n) or O(n) |
| 10,000,000 | O(n) |

If `n` can be 100,000, then n² is 10 billion steps. The problem is telling you not to use nested loops.

## 2. Arrays

An array is a row of equal-sized boxes sitting next to each other in memory.

```text
index:   0   1   2   3
value: [ 8 | 3 | 5 | 1 ]
```

| Operation | Cost | Why |
|---|---|---|
| read `a[i]` | O(1) | the address is computed directly |
| push at the end | O(1) on average | there is usually spare room |
| insert or remove in the middle | O(n) | everything after it shifts |
| find a value | O(n) | you may check every box |

The weak spot is the last row: **arrays are slow at "is this value in here?"** Hashing fixes that.

## 3. Hashing

A hash table also stores data in an array, but it **computes** where each value goes:

1. Run the key through a hash function, which turns it into a big number.
2. Reduce that number to a slot in the array.
3. Store the key there.

To look a key up, repeat the calculation and check that slot. No scan is needed.

```text
"cat" -> hash -> 9274 -> 9274 % 8 = slot 2
```

Two keys can land in the same slot. This is a **collision**, and the table handles it by also comparing the actual keys. With a good hash function collisions stay rare, so:

- insert, lookup and remove are **O(1) on average**
- the worst case is O(n), which you mention in interviews but rarely worry about

The price is O(n) extra memory and no useful ordering. This is the **time-for-space trade**, and it is the main idea of this whole category.

### Set or map?

- **`HashSet`** answers "have I seen this?"
- **`HashMap`** answers "what do I know about this?" (its index, its count, its group)

If yes/no is enough, use a set.

## 4. The core trick: remember what you have seen

Many brute-force solutions compare every pair:

```text
for each element
    for each other element     <- this inner loop is only a search
        do they match?
```

Replace the inner search with a hash lookup, and O(n²) becomes O(n).

**The question to ask at each element: "What would I need to have seen already for this element to complete the answer?"**

### Worked example: is some number exactly double an earlier one?

At `x`, the useful earlier value is `x / 2`. So keep a set of earlier values and look for it.

```rust
use std::collections::HashSet;

fn has_double_of_earlier(nums: &[i32]) -> bool {
    let mut seen = HashSet::new();
    for &x in nums {
        if x % 2 == 0 && seen.contains(&(x / 2)) {
            return true;
        }
        seen.insert(x);
    }
    false
}

assert!(has_double_of_earlier(&[7, 3, 6]));
assert!(!has_double_of_earlier(&[6, 3]));  // 6 comes before 3
assert!(!has_double_of_earlier(&[0]));     // 0 must not match itself
```

Trace of `[7, 3, 6]`:

| x | looking for | seen before this step | result |
|---|---|---|---|
| 7 | nothing (odd) | {} | add 7 |
| 3 | nothing (odd) | {7} | add 3 |
| 6 | 3 | {7, 3} | found |

**Order matters: check first, then insert.** If you insert first, an element can match itself. The `[0]` case above would wrongly return true.

## 5. The alternative: sort first

After sorting, **equal values sit next to each other**, so you only compare neighbours.

```text
[4, 1, 3, 1] -> [1, 1, 3, 4]
```

| | Hashing | Sorting |
|---|---|---|
| Time | O(n) average | O(n log n) |
| Extra space | O(n) | little, if you may modify the input |
| Original indices | can be stored | lost unless you carry them along |

Interviewers like hearing both options and the trade-off.

## 6. Counting

When **how many** matters, map each key to a count.

### Worked example: can `note` be built from the letters in `magazine`?

```rust
use std::collections::HashMap;

fn can_build(note: &str, magazine: &str) -> bool {
    let mut available: HashMap<char, i32> = HashMap::new();
    for c in magazine.chars() {
        *available.entry(c).or_insert(0) += 1;
    }
    for c in note.chars() {
        let count = available.entry(c).or_insert(0);
        *count -= 1;
        if *count < 0 {
            return false;
        }
    }
    true
}

assert!(can_build("aab", "baac"));
assert!(!can_build("aab", "abc")); // needs two a's
```

A set would fail on the second case, because it forgets how many `a`s there were.

**Shortcut:** if the keys are only `a` to `z`, a 26-slot array is simpler and faster than a map. The letter itself gives the index:

```rust
let mut counts = [0i32; 26];
for b in "banana".bytes() {
    counts[(b - b'a') as usize] += 1;
}
assert_eq!(counts[0], 3); // a
assert_eq!(counts[1], 1); // b
```

It is O(1) space, because 26 never grows with the input. Check that the constraints promise lowercase letters first.

## 7. Rust tools

```rust
use std::collections::{HashMap, HashSet};

// Sets
let mut set = HashSet::new();
assert!(set.insert(5));         // true: 5 was new
assert!(!set.insert(5));        // false: 5 was already there
assert!(set.contains(&5));
assert_eq!(set.len(), 1);

// Build a set from a slice. Repeats collapse into one.
let from_slice: HashSet<i32> = [1, 2, 2].iter().copied().collect();
assert_eq!(from_slice.len(), 2);

// Maps
let mut map = HashMap::new();
map.insert("a", 1);             // overwrites any old value
*map.entry("a").or_insert(0) += 1;
assert_eq!(map.get("a"), Some(&2));
assert_eq!(map.get("z"), None);

// Index and value together
for (i, &x) in [10, 20].iter().enumerate() {
    assert_eq!(x, (i as i32 + 1) * 10);
}

// Sorting and neighbours
let mut v = vec![3, 1, 2];
v.sort_unstable();
assert!(v.windows(2).all(|pair| pair[0] <= pair[1]));
```

Common traps:

- `s.len()` counts **bytes**, not characters. They match only for ASCII text.
- You can't index a string with `s[i]`. Use `s.bytes()`, `s.chars()` or `s.as_bytes()[i]`.
- `usize` can't go below zero, so `i - 1` panics in debug builds when `i` is 0.
- `f64` can't be a hash key, because it doesn't implement `Eq` or `Hash`.

## 8. What to use for each problem

Try each problem first. Read its row if you don't know where to start.

| Problem | Sections | Question to ask yourself |
|---|---|---|
| Contains Duplicate | 4, 5, 7 | At each number, what earlier value would make the answer true? |
| Valid Anagram | 5, 6 | What is the same about two anagrams? What can you check before doing any work? |
| Two Sum | 4 | Which exact number completes this one? What must you remember besides the number? |

## 9. Before you submit

- [ ] Empty input, or one element
- [ ] All elements the same
- [ ] Negative numbers and zero
- [ ] The answer is at the very start or very end
- [ ] You can state the time and space complexity and why
