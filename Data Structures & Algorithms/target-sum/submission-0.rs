impl Solution {

    fn solve(i:usize, curr:i32, nums: &Vec<i32>, dp: &mut HashMap<(usize, i32), i32>) -> i32{
        if i == nums.len(){
            if curr == 0{
                return 1;
            }
            return 0;
        }

        if let Some(&ans) = dp.get(&(i, curr)){
            return ans;
        }

        let left = Self::solve(i+1, curr - nums[i], nums, dp);
        let right = Self::solve(i+1, curr + nums[i], nums, dp);

        let ans = left+right;

        dp.insert((i, curr), ans);

        ans

    }
    pub fn find_target_sum_ways(nums: Vec<i32>, target: i32) -> i32 {

        let mut dp = HashMap::new();
        Self::solve(0, target, &nums, &mut dp)
    }
}
