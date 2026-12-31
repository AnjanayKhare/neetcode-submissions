impl Solution {
    pub fn max_sub_array(nums: Vec<i32>) -> i32 {
        let mut ans = nums[0];

        let mut curr = 0;

        for n in nums{
            if curr < 0{
                curr = 0;
            }
            curr+=n;

            ans = ans.max(curr);
        }

        ans
    }
}
