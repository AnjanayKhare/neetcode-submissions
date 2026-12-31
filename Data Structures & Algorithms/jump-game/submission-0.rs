impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {

        let n = nums.len();
        let mut visited = vec![false; n];
        visited[0] = true;
        let mut last = 0;

        for i in 0..n{
            for j in max(last, i)..=(i+nums[i] as usize){
                if j>= n{
                    break;
                }
                last = max(last, j);
                visited[j] = visited[j] || visited[i];
            }
        }
        println!("{:?}", visited);

        visited[n-1]
    }
}
