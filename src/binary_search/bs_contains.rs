// returns bool of whether vec contains target
fn binary_search_contains(vec: &Vec<i32>, target: i32) -> bool {
    let arr = vec.to_owned();
    let mut l = 0;
    let mut r = vec.len()-1;

    while l <= r {
        let m = (l + r ) / 2;

        if arr[m] == target {
            return true
        } else if arr[m] > target {
            r = m;
        } else {
            l = m+1;
        }
    }

    arr[l] == target
}
