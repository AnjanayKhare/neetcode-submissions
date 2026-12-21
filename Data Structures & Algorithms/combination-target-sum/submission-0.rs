impl Solution {

    fn solve(nums:&Vec<i32>, mut target: i32, i:usize, curr: &mut Vec<i32>, ans : &mut Vec<Vec<i32>>){
        
        if target == 0{
            ans.push(curr.clone());
            return;
        }

        if target < 0{
            return;
        }
        if i >= nums.len(){
            return;
        }
        Self::solve(nums, target, i+1, curr, ans);

        while target > 0{
            target -= nums[i];
            curr.push(nums[i]);
            Self::solve(nums, target, i+1, curr, ans);
        }

        while let Some(&last) = curr.last(){
            if last == nums[i]{
                curr.pop();
                continue;
            }

            break;
        }
        
    }
    pub fn combination_sum(nums: Vec<i32>, target: i32) -> Vec<Vec<i32>> {
        let mut ans = Vec::new();
        let mut curr = Vec::new();

        Self::solve(&nums, target, 0, &mut curr, &mut ans);

        ans
    }
}
