// highest insert position to maintain sorted order
fn binary_search_last(vec: &Vec<i32>, target: i32) -> usize {
    let arr = vec.to_owned();
    let mut r = vec.len()-1;
    let mut l = 0;

    while r > l {
        let m = (r + l)/2;
        if arr[m] <= target {
            l = m + 1;
        } else {
            r = m;
        }
    }

    l
}
