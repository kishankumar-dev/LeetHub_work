impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut prefix = vec![0i64; n];

        prefix[0] = nums[0] as i64;

        for i in 1..n {
            prefix[i] = prefix[i - 1] + nums[i] as i64;
        }

        let total = prefix[n - 1];
        let mut ans = 0;
        let mut min_diff = i64::MAX;

        for i in 0..n {
            let left = prefix[i] / (i + 1) as i64;

            let right = if i == n - 1 {
                0
            } else {
                (total - prefix[i]) / (n - i - 1) as i64
            };

            let diff = (left - right).abs();

            if diff < min_diff {
                min_diff = diff;
                ans = i;
            }
        }

        ans as i32
    }
}