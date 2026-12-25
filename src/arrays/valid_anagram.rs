// Given two strings s and t, return true if the two strings are
// anagrams of each other, otherwise return false.
// Two strings are anagrams if they contain the same characters,
// with each character appearing the same number of times, regardless of order
//
//

use std::collections::HashMap;

pub fn valid_anagram(s: &str, t: &str) -> bool {
    if s.len() != t.len() {
        return false;
    }
    let mut available_chars: HashMap<char, i32> = HashMap::new();
    // or HashMap::with_capcacity(26) since there are 26 alphabets

    for ch in s.chars() {
        available_chars
            .entry(ch)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    for ch in t.chars() {
        let ct = available_chars.entry(ch).or_insert(0);
        *ct -= 1;
        if *ct < 0 {
            return false;
        }
    }
    true
}

pub fn valid_anagram_fast(s: &str, t: &str) -> bool {
    if s.len() != t.len() {
        return false;
    }

    let mut counts = [0i32; 26];
    for c in s.bytes() {
        counts[(c - b'a') as usize] += 1;
    }
    for c in t.bytes() {
        let c_count = &mut counts[(c - b'a') as usize];
        *c_count -= 1;
        if *c_count < 0 {
            return false;
        }
    }
    true
}
// Say this in an interview: "If the lengths differ, they can't be anagrams.
// Otherwise I count the letters in s and subtract the letters in t.
// If a count goes below zero, t has a letter s doesn't, so I return false.
// That's O(n) time, and O(1) space because there are at most 26 different
// letters."

#[cfg(test)]
mod tests {
    use crate::arrays::valid_anagram::{valid_anagram, valid_anagram_fast};

    #[test]
    fn valid_anagram_test() {
        assert!(valid_anagram("racecar", "carrace"));
        assert!(!valid_anagram("jar", "jam"));
        assert!(valid_anagram("x", "x"));
        assert!(!valid_anagram("ab", "a"));
        assert!(!valid_anagram("aab", "abb"));
    }

    #[test]
    fn valid_anagram_fast_test() {
        assert!(valid_anagram_fast("racecar", "carrace"));
        assert!(!valid_anagram_fast("jar", "jam"));
        assert!(valid_anagram_fast("x", "x"));
        assert!(!valid_anagram_fast("ab", "a"));
        assert!(!valid_anagram_fast("aab", "abb"));
    }
}
// Example 1:
// Input: s = "racecar", t = "carrace"
// Output: true
//
// Example 2:
// Input: s = "jar", t = "jam"
// Output: false
//
// Example 3:
// Input: s = "x", t = "x"
// Output: true
//
// Constraints:
//
// 1 <= s.length, t.length <= 5 * 10^4
// s and t consist of lowercase English letters.
