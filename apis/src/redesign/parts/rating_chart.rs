use leptos::prelude::*;

const WIDTH: f64 = 100.0;
const HEIGHT: f64 = 100.0;
const INSET: f64 = 3.0;

#[derive(Clone, PartialEq)]
pub struct RatingSeries {
    pub stroke: &'static str,
    /// (unix time, rating), oldest first.
    pub points: Vec<(i64, u64)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds {
    start: i64,
    end: i64,
    low: u64,
    high: u64,
}

fn bounds(series: &[RatingSeries], now: i64) -> Option<Bounds> {
    let points = || series.iter().flat_map(|series| series.points.iter());
    Some(Bounds {
        start: points().map(|(time, _)| *time).min()?,
        end: points().map(|(time, _)| *time).max()?.max(now),
        low: points().map(|(_, rating)| *rating).min()?,
        high: points().map(|(_, rating)| *rating).max()?,
    })
}

/// The bounds widened to round numbers, with the values to rule lines at.
fn ruled(bounds: Bounds) -> (Bounds, Vec<u64>) {
    let step = match bounds.high - bounds.low {
        0..=400 => 100,
        401..=1000 => 250,
        _ => 500,
    };
    let low = bounds.low / step * step;
    let high = bounds.high.div_ceil(step).max(low / step + 1) * step;
    let ticks = (low..=high).rev().step_by(step as usize).collect();
    (
        Bounds {
            low,
            high,
            ..bounds
        },
        ticks,
    )
}

/// Polyline points; the last rating is carried on to the right edge.
fn polyline(points: &[(i64, u64)], bounds: Bounds) -> String {
    let span = (bounds.end - bounds.start).max(1) as f64;
    let range = (bounds.high - bounds.low) as f64;
    let y = |rating: u64| {
        if range == 0.0 {
            HEIGHT / 2.0
        } else {
            INSET + (HEIGHT - 2.0 * INSET) * (bounds.high - rating) as f64 / range
        }
    };
    let carried = points.last().map(|(_, rating)| (bounds.end, *rating));
    points
        .iter()
        .copied()
        .chain(carried)
        .map(|(time, rating)| {
            let x = WIDTH * (time - bounds.start) as f64 / span;
            format!("{x:.1},{:.1}", y(rating))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[component]
pub fn RatingChart(series: Vec<RatingSeries>, now: i64) -> impl IntoView {
    bounds(&series, now).map(|bounds| {
        let (bounds, ticks) = ruled(bounds);
        let gridlines = ticks
            .iter()
            .enumerate()
            .map(|(index, _)| {
                let y = INSET + (HEIGHT - 2.0 * INSET) * index as f64 / (ticks.len() - 1) as f64;
                view! {
                    <line
                        x1="0"
                        x2=WIDTH
                        y1=y
                        y2=y
                        stroke="var(--hg-border)"
                        stroke-dasharray="4 4"
                        vector-effect="non-scaling-stroke"
                    />
                }
            })
            .collect_view();
        view! {
            <div class="flex gap-2">
                <div class="flex flex-col justify-between tabular-nums type-micro text-muted-foreground">
                    {ticks.into_iter().map(|tick| view! { <span>{tick}</span> }).collect_view()}
                </div>
                <svg
                    viewBox=format!("0 0 {WIDTH} {HEIGHT}")
                    preserveAspectRatio="none"
                    aria-hidden="true"
                    class="flex-1 min-w-0 h-40"
                >
                    {gridlines}
                    {series
                        .into_iter()
                        .map(|series| {
                            view! {
                                <polyline
                                    points=polyline(&series.points, bounds)
                                    fill="none"
                                    stroke=series.stroke
                                    stroke-width="1.5"
                                    stroke-linejoin="round"
                                    stroke-linecap="round"
                                    vector-effect="non-scaling-stroke"
                                />
                            }
                        })
                        .collect_view()}
                </svg>
            </div>
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn series(points: &[(i64, u64)]) -> RatingSeries {
        RatingSeries {
            stroke: "red",
            points: points.to_vec(),
        }
    }

    #[test]
    fn all_lines_share_one_scale() {
        let lines = [series(&[(0, 1000), (10, 2000)]), series(&[(5, 1500)])];
        let bounds = bounds(&lines, 20).expect("points");
        assert_eq!(
            polyline(&lines[0].points, bounds),
            "0.0,97.0 50.0,3.0 100.0,3.0"
        );
        assert_eq!(polyline(&lines[1].points, bounds), "25.0,50.0 100.0,50.0");
    }

    #[test]
    fn nothing_played_draws_nothing() {
        assert_eq!(bounds(&[series(&[])], 20), None);
    }
}
