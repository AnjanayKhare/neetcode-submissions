impl Solution {

    
    pub fn max_coins(mut nums: Vec<i32>) -> i32 {
        nums.insert(0, 1);
        nums.push(1);
        fn solve(l:usize, h:usize, nums: &Vec<i32>, dp : &mut HashMap<(usize, usize), i32>) -> i32{
            if let Some(&ans) = dp.get(&(l, h)){
                return ans;
            }
            if l>h{
                return 0;
            }
            let mut ans = 0;
            for i in l..=h{
                let coins = nums[i] * nums[l-1] * nums[h+1];
                ans = max(ans, coins+solve(l, i-1, nums, dp) + solve(i+1, h, nums, dp));
            }

            dp.insert((l, h), ans);
            ans
        }
        let mut dp = HashMap::new();
        solve(1, nums.len() - 2, &nums, &mut dp)
    }
}
