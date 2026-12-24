// Given an integer array nums, return true if any value appears at least twice in the array, and return false if every element is distinct.
//

use std::collections::HashSet;

pub fn contains_duplicates(nums: &[i32]) -> bool {
    let mut seen = HashSet::with_capacity(nums.len());
    for num in nums {
        if !seen.insert(num) {
            return true;
        }
    }
    false
}

// EXP: I keep a set of the numbers I've seen. If inserting one fails,
// it's a duplicate, so I return true. That's O(n) time on average
// and O(n) space. If memory mattered more, I'd sort in place and
// compare neighbours, which is O(n log n) time with very little extra space."

#[cfg(test)]
mod test {
    use crate::arrays::contains_duplicates::contains_duplicates;

    #[test]
    fn duplicate_ex_one() {
        assert!(contains_duplicates(&[1, 2, 3, 1]));
        assert!(!contains_duplicates(&[1, 2, 3, 4]));
        assert!(contains_duplicates(&[1, 1, 1, 3, 3, 4, 3, 2, 4, 2]));
        assert!(!contains_duplicates(&[7]));
    }
}
// Example 1:
// Input: nums = [1,2,3,1]
// Output: true
//
// Explanation:
// The element 1 occurs at the indices 0 and 3.
//
// Example 2:
// Input: nums = [1,2,3,4]
// Output: false
//
// Explanation:
// All elements are distinct.
//
// Example 3:
// Input: nums = [1,1,1,3,3,4,3,2,4,2]
// Output: true
//
// Constraints:
//
// 1 <= nums.length <= 105
// -109 <= nums[i] <= 109
