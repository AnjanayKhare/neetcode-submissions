impl Solution {


    fn solve(target : i32, i:usize, nums: &Vec<i32>, dp: &mut HashMap<(i32, usize), bool>) -> bool{
        if target == 0{
            return true;
        }
        if let Some(&ans) = dp.get(&(target, i)){
            return ans;
        }

        if (target < 0) || (i >= nums.len()) {
            return false;
        }

        let take = Self::solve(target - nums[i], i+1, nums, dp);
        let no_take = Self::solve(target, i+1, nums, dp);
        
        let ans = take || no_take;
        dp.insert((target, i), ans);
        ans
    }
    pub fn can_partition(nums: Vec<i32>) -> bool {

        // IDEA : if sum(s1) == sum(s2) == x 
        // x + x = sum(nums) => x = sum(nums) / 2
        // hence find a subset that sums upto sum(nums) / 2
        let sm = nums.iter().sum::<i32>();
        if sm % 2 == 1{
            // println!("{}", sm);
            return false;
        }
        let terget = sm/2;
        let mut dp = HashMap::new();
        // println!("{}", terget);
        Self::solve(terget, 0, &nums, &mut dp)
    }
}
