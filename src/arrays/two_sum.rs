// You are given an array of integers nums and an integer target, return indices of the two numbers such that they add up to target.
// You may assume that each input would have exactly one solution, and you may not use the same element twice.
// You can return the answer in any order.

use std::collections::HashMap;

pub fn two_sum_o_n2(nums: &[i64], target: i64) -> Option<(usize, usize)> {
    for (i, &a) in nums.iter().enumerate() {
        let remaining = target - a;
        if let Some(offset) = nums[i + 1..].iter().position(|&b| b == remaining) {
            return Some((i, i + offset + 1));
        }
    }
    None
}

pub fn two_sum_o_n(nums: &[i64], target: i64) -> Option<(usize, usize)> {
    let mut num_map = HashMap::with_capacity(nums.len());
    for (i, &a) in nums.iter().enumerate() {
        let remaining = target - a;
        if let Some(&found) = num_map.get(&remaining) {
            return Some((i, found));
        }

        num_map.insert(a, i);
    }
    None
}

// Example 1:
// Input: nums = [2,7,11,15], target = 9
// Output: [0,1]
// Explanation:
// The sum of nums[0] and nums[1] is 2 + 7 = 9, which equals the target. Therefore, the indices [0, 1] are returned.

// Example 2:
// Input: nums = [3,2,4], target = 6
// Output: [1,2]
// Explanation:
// The sum of nums[1] and nums[2] is 2 + 4 = 6, which equals the target. Therefore, the indices [1, 2] are returned.

// Example 3:
// Input: nums = [3,3], target = 6
// Output: [0,1]
// Explanation:
// The sum of nums[0] and nums[1] is 3 + 3 = 6, which equals the target. Therefore, the indices [0, 1] are returned.

// Constraints:
// 2 <= nums.length <= 104
// -109 <= nums[i] <= 109
// -109 <= target <= 109
// Only one valid answer exists.

#[cfg(test)]
mod tests {
    use super::*;

    type Solver = fn(&[i64], i64) -> Option<(usize, usize)>;
    const SOLVERS: [(&str, Solver); 2] = [("o_n2", two_sum_o_n2), ("o_n", two_sum_o_n)];

    /// Runs every solver and returns its answer with the smaller index first.
    fn solve_all(nums: &[i64], target: i64) -> Vec<(&'static str, Option<(usize, usize)>)> {
        SOLVERS
            .iter()
            .map(|&(name, f)| (name, f(nums, target).map(|(a, b)| (a.min(b), a.max(b)))))
            .collect()
    }

    fn assert_pair(nums: &[i64], target: i64, expected: (usize, usize)) {
        for (name, got) in solve_all(nums, target) {
            assert_eq!(got, Some(expected), "{name}: nums={nums:?} target={target}");
        }
    }

    fn assert_none(nums: &[i64], target: i64) {
        for (name, got) in solve_all(nums, target) {
            assert_eq!(got, None, "{name}: nums={nums:?} target={target}");
        }
    }

    #[test]
    fn example_1() {
        assert_pair(&[2, 7, 11, 15], 9, (0, 1));
    }

    #[test]
    fn example_2() {
        assert_pair(&[3, 2, 4], 6, (1, 2));
    }

    #[test]
    fn example_3_duplicates() {
        assert_pair(&[3, 3], 6, (0, 1));
    }

    #[test]
    fn pair_at_far_ends() {
        assert_pair(&[1, 5, 6, 7, 9], 10, (0, 4));
    }

    #[test]
    fn zeros() {
        assert_pair(&[0, 4, 3, 0], 0, (0, 3));
    }

    #[test]
    fn does_not_use_same_element_twice() {
        // 3 + 3 == 6, but there is only one 3.
        assert_none(&[3], 6);
        assert_pair(&[3, 1, 5], 6, (1, 2));
    }

    #[test]
    fn no_solution() {
        assert_none(&[1, 2, 3], 100);
    }

    #[test]
    fn empty_and_single() {
        assert_none(&[], 0);
        assert_none(&[5], 5);
    }

    #[test]
    fn values_larger_than_target_do_not_underflow() {
        assert_pair(&[100, 1, 50, 2], 3, (1, 3));
    }
}
