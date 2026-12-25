// Given an array of strings strs, group all anagrams together into sublists.
// You may return the output in any order.
//
// An anagram is a string that contains the exact same characters as
// another string, but the order of the characters can be different.
//

use std::collections::HashMap;

pub fn group_anagram(strs: Vec<String>) -> Vec<Vec<String>> {
    let mut groups: HashMap<[i32; 26], Vec<String>> = HashMap::new();
    for st in strs {
        let mut counts = [0i32; 26];
        for c in st.bytes() {
            counts[(c - b'a') as usize] += 1;
        }
        groups.entry(counts).or_default().push(st);
    }
    groups.into_values().collect()
}
// Say this in an interview: "Anagrams have identical letter counts, so I
// use the 26 counts as a hash map key and collect words under it.
// With n words of up to m letters, that's O(n · m) time and O(n · m) space
// for the output. Sorting each word as the key also works, but
// costs O(n · m log m)."
//
// Lesson from the bug: when a variable describes one item, create it inside the loop. When it describes everything so far, like groups, create it outside.
//
#[cfg(test)]
mod tests {
    use super::*;

    fn sorted_groups(words: &[&str]) -> Vec<Vec<String>> {
        let input = words.iter().map(|w| w.to_string()).collect();
        let mut groups = group_anagram(input);
        for group in &mut groups {
            group.sort();
        }
        groups.sort();
        groups
    }

    #[test]
    fn groups_anagrams() {
        assert_eq!(
            sorted_groups(&["act", "pots", "tops", "cat", "stop", "hat"]),
            vec![
                vec!["act", "cat"],
                vec!["hat"],
                vec!["pots", "stop", "tops"]
            ]
        );
    }

    #[test]
    fn single_and_empty_words() {
        assert_eq!(sorted_groups(&["x"]), vec![vec!["x"]]);
        assert_eq!(sorted_groups(&["", "a", ""]), vec![vec!["", ""], vec!["a"]]);
    }
}
// Example 1:
// Input: strs = ["act","pots","tops","cat","stop","hat"]
// Output: [["hat"],["act", "cat"],["stop", "pots", "tops"]]
//
// Example 2:
// Input: strs = ["x"]
// Output: [["x"]]
//
// Example 3:
// Input: strs = [""]
// Output: [[""]]
// Constraints:
//
// 1 <= strs.length <= 10000.
// 0 <= strs[i].length <= 100
// strs[i] is made up of lowercase English letters.
