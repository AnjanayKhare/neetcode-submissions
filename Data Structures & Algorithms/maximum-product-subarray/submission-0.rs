impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i32 {


        let n = nums.len();
        let mut ans = nums[0];
        let mut mn = 1;
        let mut mx = 1;

        for i in 0..n{
            let temp = mn*nums[i];
            mn = min(min(mn*nums[i], mx*nums[i]), nums[i]);
            mx = max(max(temp, mx*nums[i]), nums[i]);
            ans = mx.max(mn).max(ans);
        }

        ans
    }
}
