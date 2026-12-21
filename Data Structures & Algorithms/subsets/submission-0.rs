

impl Solution {

    fn solve(count: &Vec<(i32, i32)>, i:usize, curr:&mut Vec<i32>, ans : &mut Vec<Vec<i32>>){
        if i >= count.len(){
            ans.push(curr.clone());
            return;
        }

        let ele = count[i].0;
        let max_ith_ele = count[i].1;
        Self::solve(count, i+1, curr, ans);
        for _ in 0..max_ith_ele{
            curr.push(ele);
            Self::solve(count, i+1, curr, ans);
        }

        for _ in 0..max_ith_ele{
            curr.pop();
        }
    }
    pub fn subsets(nums: Vec<i32>) -> Vec<Vec<i32>> {
        let mut map = HashMap::new();
        let mut count = Vec::<(i32, i32)>::new();
        for n in nums{
            *map.entry(n).or_insert(0) += 1;
        }

        for (key, val) in map{
            count.push((key, val));
        }

        let mut curr = Vec::new();
        let mut ans = Vec::new();

        Self::solve(&count, 0, &mut curr, &mut ans);


        ans
    }
}
