use leptos::prelude::*;

const WIDTH: f64 = 100.0;
const HEIGHT: f64 = 24.0;
// Keeps the stroke inside the box at the highest and lowest points.
const INSET: f64 = 2.0;

/// The values as polyline points. A single value is drawn as a flat line.
fn points(values: &[u64]) -> String {
    let (Some(&min), Some(&max)) = (values.iter().min(), values.iter().max()) else {
        return String::new();
    };
    let range = (max - min) as f64;
    let y = |value: u64| {
        if range == 0.0 {
            HEIGHT / 2.0
        } else {
            INSET + (HEIGHT - 2.0 * INSET) * (max - value) as f64 / range
        }
    };
    if let [value] = values {
        return format!("0,{0:.1} {WIDTH},{0:.1}", y(*value));
    }
    let step = WIDTH / (values.len() - 1) as f64;
    values
        .iter()
        .enumerate()
        .map(|(index, value)| format!("{:.1},{:.1}", step * index as f64, y(*value)))
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn Sparkline(values: Vec<u64>) -> impl IntoView {
    view! {
        <svg
            viewBox=format!("0 0 {WIDTH} {HEIGHT}")
            preserveAspectRatio="none"
            aria-hidden="true"
            class="w-full h-6 text-primary dark:text-ring"
        >
            <polyline
                points=points(&values)
                fill="none"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linejoin="round"
                stroke-linecap="round"
                vector-effect="non-scaling-stroke"
            />
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::points;

    #[test]
    fn highest_is_at_the_top_and_lowest_at_the_bottom() {
        assert_eq!(points(&[10, 20, 15]), "0.0,22.0 50.0,2.0 100.0,12.0");
    }

    #[test]
    fn flat_histories_sit_in_the_middle() {
        assert_eq!(points(&[7]), "0,12.0 100,12.0");
        assert_eq!(points(&[7, 7]), "0.0,12.0 100.0,12.0");
        assert_eq!(points(&[]), "");
    }
}
