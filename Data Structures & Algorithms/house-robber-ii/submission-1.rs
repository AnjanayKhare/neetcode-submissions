impl Solution {
    fn _solve(nums:&[i32]) -> i32{
        if nums.len() == 0{
            return 0;
        }

        if nums.len() == 1{
            return nums[0];
        }

        let n = nums.len();
        let mut dp = vec![0;n];
        dp[0] = nums[0];
        dp[1] = max(nums[0], nums[1]);

        for i in 2..n{
            dp[i] = max(
                dp[i-1],
                dp[i-2] + nums[i]
            );
        }

        dp[n-1]
    }
    pub fn rob(nums: Vec<i32>) -> i32 {

        if nums.len() == 1{
            return nums[0];
        }
        
        return max(Self::_solve(&nums[1..]), Self::_solve(&nums[..nums.len()-1]));
    }
}
