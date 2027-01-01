impl Solution {
    pub fn jump(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let mut dist = vec![-1;n];

        dist[0] = 0;

        let mut q = VecDeque::new();
        q.push_back(0);

        while let Some(i) = q.pop_front(){
            
            // let d = dist[i];
            for j in (i+1)..=(i+nums[i] as usize){
                // println!("{} {}", i, j);
                if (j < n) && (j-i <= nums[i] as usize) && (dist[j] == -1){
                    q.push_back(j);
                    dist[j] = dist[i] + 1;
                }
            }
        }

        // println!("{:?}", dist);

        dist[n-1]
    }
}
