/// Iterate and maintain a sum from the beginning, exactly when you reach sum >= target run a while loop
/// to remove elements from the left side pointer and left++, until sum < target. The final length is
/// the smallest difference between (right - left + 1); "left + 1 because we want element count not index diff".
pub fn min_sub_array_len(target: i32, nums: Vec<i32>) -> i32 {
    let mut min_len: Option<usize> = None;
    let mut left = 0;
    let mut sum = 0;
    for (right, &num) in nums.iter().enumerate() {
        sum += num;
        while sum >= target {
            let length = right - left + 1;
            min_len = Some(min_len.map_or(length, |best| best.min(length)));
            sum -= nums[left];
            left += 1;
        }
    }
    min_len.unwrap_or(0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(min_sub_array_len(7, vec![2, 3, 1, 2, 4, 3]), 2);
    }

    #[test]
    fn example_2() {
        assert_eq!(min_sub_array_len(4, vec![1, 4, 4]), 1);
    }

    #[test]
    fn example_3_no_solution() {
        assert_eq!(min_sub_array_len(11, vec![1, 1, 1, 1, 1, 1, 1, 1]), 0);
    }

    // Single-element arrays: exact match, exceeds target, and below target.
    #[test]
    fn edge_single_element() {
        assert_eq!(min_sub_array_len(5, vec![5]), 1);
        assert_eq!(min_sub_array_len(5, vec![10]), 1);
        assert_eq!(min_sub_array_len(6, vec![5]), 0);
    }

    // Entire array sums to exact target (catches `>` instead of `>=` and `right - left` off-by-one).
    #[test]
    fn edge_entire_array_exact_match() {
        assert_eq!(min_sub_array_len(15, vec![1, 2, 3, 4, 5]), 5);
    }

    // Total sum is target - 1 (catches unreset sentinel values like usize::MAX or n + 1).
    #[test]
    fn edge_total_sum_one_short() {
        assert_eq!(min_sub_array_len(16, vec![1, 2, 3, 4, 5]), 0);
    }

    // Huge element at end requires shrinking every prior element (catches `if` vs `while` and left >= right).
    #[test]
    fn edge_huge_element_at_end_many_shrinks() {
        assert_eq!(min_sub_array_len(10, vec![1, 1, 1, 1, 100]), 1);
    }

    // Shorter valid subarray appears at the end ([3, 4, 5] = 12).
    #[test]
    fn edge_shorter_window_at_end() {
        assert_eq!(min_sub_array_len(11, vec![1, 2, 3, 4, 5]), 3);
    }

    // Classic LeetCode case: shrinking from the front discovers length-2 matches ([5, 10], [10, 7]).
    #[test]
    fn edge_front_shrink_finds_pair() {
        assert_eq!(min_sub_array_len(15, vec![5, 1, 3, 5, 10, 7, 4, 9, 2, 8]), 2);
    }

    // Classic LeetCode case: must remain contiguous (greedy/sorting largest-first wrongly returns 7).
    #[test]
    fn edge_contiguous_required_not_greedy() {
        assert_eq!(min_sub_array_len(213, vec![12, 28, 83, 4, 25, 26, 25, 2, 25, 25, 25, 12]), 8);
    }

    // Max constraint values (target = 10^9, n = 10^5): catches small sentinels and narrow integer types.
    #[test]
    fn edge_max_constraints_full_array() {
        assert_eq!(min_sub_array_len(1_000_000_000, vec![10_000; 100_000]), 100_000);
    }
}
