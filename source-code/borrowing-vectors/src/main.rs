#[derive(Debug, PartialEq)]
enum NormalizeError {
    EmptyInput,
    NonFiniteMean,
    ZeroMean,
    NonFiniteOutput,
}

fn mean(data: &[f64]) -> f64 {
    let sum = data.iter().fold(0.0, |sum, &value| sum + value);
    sum / data.len() as f64
}

fn normalize(data: &mut [f64]) -> Result<(), NormalizeError> {
    if data.is_empty() {
        return Err(NormalizeError::EmptyInput);
    }

    let mean_value = mean(data);
    if !mean_value.is_finite() {
        return Err(NormalizeError::NonFiniteMean);
    }
    if mean_value == 0.0 {
        return Err(NormalizeError::ZeroMean);
    }

    // The largest magnitude gives the largest quotient magnitude. Check it
    // before writing any values so a failed normalization leaves the data intact.
    let largest_magnitude = data.iter().map(|value| value.abs()).fold(0.0, f64::max);
    if !(largest_magnitude / mean_value).is_finite() {
        return Err(NormalizeError::NonFiniteOutput);
    }

    for value in data.iter_mut() {
        *value /= mean_value;
    }
    Ok(())
}

fn main() {
    let mut data = vec![3.1, 2.4, 5.6, 1.2, 4.8];
    println!("Original data: {:?}", data);

    {
        let first_value = &data[0];
        let initial_mean = mean(&data);
        println!("First value: {first_value}");
        println!("Mean: {initial_mean:.3}");
    }

    // Uncommenting these lines breaks Rust's borrowing rules:
    //
    // {
    //     let first_value = &data[0];
    //     normalize(&mut data).expect("demo data should be valid");
    //     println!("First value before normalization: {first_value}");
    // }
    //
    // `first_value` is a shared borrow into `data`.  Since that borrow is used
    // after the call to `normalize`, Rust will not allow `data` to be mutably
    // borrowed by `normalize(&mut data)` in between.

    normalize(&mut data).expect("demo data should be valid");
    println!("Normalized data: {:?}", data);
    let new_mean = mean(&data);
    println!("New Mean after normalization: {:.3}", new_mean);

    for mut example in [vec![1.0, -1.0], vec![1.0e16, 1.0, -1.0e16]] {
        println!("\nInput: {example:?}, computed mean: {}", mean(&example));
        match normalize(&mut example) {
            Ok(()) => println!("Normalized data: {example:?}"),
            Err(error) => println!("{error:?}, data after the call: {example:?}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_to_unit_mean_at_different_scales() {
        const TOLERANCE: f64 = 8.0 * f64::EPSILON;

        for scale in [1.0e-200, 1.0, 1.0e200] {
            let mut data = [2.0 * scale, 4.0 * scale];
            assert_eq!(normalize(&mut data), Ok(()));
            assert!((data[0] - 2.0 / 3.0).abs() <= TOLERANCE);
            assert!((data[1] - 4.0 / 3.0).abs() <= TOLERANCE);
            assert!((mean(&data) - 1.0).abs() <= TOLERANCE);
        }
    }

    #[test]
    fn rejects_a_true_zero_mean_without_mutating_data() {
        let original = [1.0, -1.0];
        let mut data = original;
        assert_eq!(normalize(&mut data), Err(NormalizeError::ZeroMean));
        assert_eq!(data, original);
    }

    #[test]
    fn summation_order_can_lose_a_nonzero_mean() {
        let original = [1.0e16, 1.0, -1.0e16];
        let reordered = [1.0e16, -1.0e16, 1.0];
        assert_eq!(mean(&original), 0.0);
        assert_eq!(mean(&reordered), 1.0 / 3.0);

        let mut data = original;
        assert_eq!(normalize(&mut data), Err(NormalizeError::ZeroMean));
        assert_eq!(data, original);
    }

    #[test]
    fn rejects_empty_input_and_non_finite_means() {
        assert_eq!(normalize(&mut []), Err(NormalizeError::EmptyInput));
        for mut data in [[f64::NAN, 1.0], [f64::INFINITY, 1.0], [f64::MAX; 2]] {
            assert_eq!(normalize(&mut data), Err(NormalizeError::NonFiniteMean));
        }
    }

    #[test]
    fn rejects_quotient_overflow_without_mutating_data() {
        let original = [1.0, -1.0, 4.0, -4.0, 1.0e-307];
        let mut data = original;
        assert_eq!(normalize(&mut data), Err(NormalizeError::NonFiniteOutput));
        assert_eq!(data, original);
    }
}
