fn bubble_sort(vec: &Vec<i32>) -> Vec<i32> {
    let mut arr = vec.to_owned();
    let mut swapped;
    let n = arr.len();

    for i in 0..n {
        swapped = false;

        for j in 1..(n-i) {
            if arr[j] < arr[j-1] {
                arr.swap(j, j-1);
                swapped = true;
            }
        }

        if !swapped {
            return arr;
        }
    }

    arr
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_arr() {
        let input = vec![];
        let output = bubble_sort(&input);
        assert_eq!(input, output);
        assert_eq!(output, vec![]);
    }

    #[test]
    fn bubble_test_1() {
        let input = vec![3, 1, 2];
        let output = bubble_sort(&input);
        assert_eq!(output, vec![1, 2, 3]);
    }

    #[test]
    fn bubble_test_2() {
        let input = vec![1, 2, 3, 8, 7, 6, 5, 4, 3];
        let output = bubble_sort(&input);
        assert_eq!(output, vec![1, 2, 3, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn bubble_test_3() {
        let input = vec![1, 0, 0, 0, 3];
        let output = bubble_sort(&input);
        assert_eq!(output, vec![0, 0, 0, 1, 3]);
    }

    #[test]
    fn bubble_test_4() {
        let input = vec![-1, -2, -3, -4, 0, 1, 2, 4, 3];
        let output = bubble_sort(&input);
        assert_eq!(output, vec![-4, -3, -2, -1, 0, 1, 2, 3, 4]);
    }
}
