fn selection_sort(vec: &Vec<i32>) -> Vec<i32> {
    let mut arr = vec.to_owned();
    // edge case
    if arr.is_empty() {
        return arr;
    }

    // invariant: every index below p is part of a sorted subarray
    for p in 0..arr.len() {
        let mut lowest_index: usize = p;
        let mut lowest_value = arr[p];

        // find lowest value in the non-sorted portion of the array
        for i in p..arr.len() {
            if arr[i] < lowest_value {
                lowest_index = i;
                lowest_value = arr[i];
            }
        }

        // swap p with the value at the lowest index
        arr[lowest_index] = arr[p];
        arr[p] = lowest_value;
    }

    arr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_arr() {
        let input = vec![];
        let output = selection_sort(&input);
        assert_eq!(input, output);
        assert_eq!(output, vec![]);
    }

    #[test]
    fn selection_test_1() {
        let input = vec![3, 1, 2];
        let output = selection_sort(&input);
        assert_eq!(output, vec![1, 2, 3]);
    }

    #[test]
    fn selection_test_2() {
        let input = vec![1, 2, 3, 8, 7, 6, 5, 4, 3];
        let output = selection_sort(&input);
        assert_eq!(output, vec![1, 2, 3, 3, 4, 5, 6, 7, 8]);
    }

    #[test]
    fn selection_test_3() {
        let input = vec![1, 0, 0, 0, 3];
        let output = selection_sort(&input);
        assert_eq!(output, vec![0, 0, 0, 1, 3]);
    }

    #[test]
    fn selection_test_4() {
        let input = vec![-1, -2, -3, -4, 0, 1, 2, 4, 3];
        let output = selection_sort(&input);
        assert_eq!(output, vec![-4, -3, -2, -1, 0, 1, 2, 3, 4]);
    }
}
