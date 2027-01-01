impl Solution {
    pub fn can_complete_circuit(gas: Vec<i32>, cost: Vec<i32>) -> i32 {

        if gas.iter().sum::<i32>() < cost.iter().sum::<i32>(){
            return -1;
        }

        let n = gas.len();
        let mut total = 0;
        let mut ans = 0;
        for i in 0..n{
            let this = gas[i]-cost[i];
            total += this;
            if total < 0{
                ans = (i+1) as i32;
                total = 0;

            }
            // println!("{}", gas[i]-cost[i]);
        }
        ans
    }
}
