use egui_plot::{Bar, BarChart};
use fluent_zero::t;

pub struct SizeDistributionChart {
    pub cached_counts: Option<[u64; 8]>,
    pub last_snapshot_ptr: usize,
}

impl SizeDistributionChart {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cached_counts: None,
            last_snapshot_ptr: 0,
        }
    }
}

impl Default for SizeDistributionChart {
    fn default() -> Self {
        Self::new()
    }
}

impl super::StatsChart for SizeDistributionChart {
    type Output = [u64; 8];

    fn compute(&mut self, snapshot: &crate::arena::FileArenaSnapshot) -> Self::Output {
        // Bucket allocations:
        // 0: < 10 KB
        // 1: 10 KB - 100 KB
        // 2: 100 KB - 1 MB
        // 3: 1 MB - 10 MB
        // 4: 10 MB - 100 MB
        // 5: 100 MB - 1 GB
        // 6: 1 GB - 10 GB
        // 7: > 10 GB
        let mut counts = [0u64; 8];

        for node in snapshot.nodes.iter() {
            if node.is_directory() {
                continue;
            }
            let size = node.size;

            // Branchless comparison flags
            let b1 = (size >= 10_000) as usize;
            let b2 = (size >= 100_000) as usize;
            let b3 = (size >= 1_000_000) as usize;
            let b4 = (size >= 10_000_000) as usize;
            let b5 = (size >= 100_000_000) as usize;
            let b6 = (size >= 1_000_000_000) as usize;
            let b7 = (size >= 10_000_000_000) as usize;

            // The sum of satisfied thresholds yields the precise destination bucket index
            let bucket_idx = b1 + b2 + b3 + b4 + b5 + b6 + b7;
            counts[bucket_idx] += 1;
        }
        counts
    }
}

impl super::StatComponent for SizeDistributionChart {
    fn render(
        &mut self,
        ui: &mut eframe::egui::Ui,
        snapshot: &crate::arena::FileArenaSnapshot,
        _context: &mut super::StatContext,
    ) {
        use super::StatsChart;
        let snapshot_ptr = std::sync::Arc::as_ptr(&snapshot.nodes) as usize;
        let needs_rebuild = self.cached_counts.is_none() || self.last_snapshot_ptr != snapshot_ptr;

        if needs_rebuild {
            self.cached_counts = Some(self.compute(snapshot));
            self.last_snapshot_ptr = snapshot_ptr;
        }

        if let Some(counts) = &self.cached_counts {
            let labels = [
                "< 10 KB",
                "10 KB - 100 KB",
                "100 KB - 1 MB",
                "1 MB - 10 MB",
                "10 MB - 100 MB",
                "100 MB - 1 GB",
                "1 GB - 10 GB",
                "> 10 GB",
            ];

            let bars: Vec<Bar> = counts
                .iter()
                .enumerate()
                .map(|(i, &count)| {
                    #[allow(clippy::cast_precision_loss)]
                    let index = i as f64;
                    #[allow(clippy::cast_precision_loss)]
                    let count = count as f64;

                    Bar::new(index, count)
                        .name(labels[i])
                        .fill(crate::colors::get_plot_data())
                })
                .collect();

            let bar_chart = BarChart::new(t!("plot-axis-count"), bars).width(0.6);

            let formatter = |mark: egui_plot::GridMark, _range: &std::ops::RangeInclusive<f64>| {
                let labels = [
                    "< 10 KB",
                    "10 KB - 100 KB",
                    "100 KB - 1 MB",
                    "1 MB - 10 MB",
                    "10 MB - 100 MB",
                    "100 MB - 1 GB",
                    "1 GB - 10 GB",
                    "> 10 GB",
                ];
                let val = mark.value.round() as usize;
                if val < labels.len() {
                    labels[val].to_string()
                } else {
                    String::new()
                }
            };

            let x_grid = |_input: egui_plot::GridInput| {
                let mut marks = vec![];
                for i in 0..8 {
                    marks.push(egui_plot::GridMark {
                        value: i as f64,
                        step_size: 1.0,
                    });
                }
                marks
            };

            let x_axes = vec![
                egui_plot::AxisHints::new_x()
                    .label(t!("plot-axis-size-range"))
                    .formatter(formatter),
            ];

            let plot = egui_plot::Plot::new("size_dist_plot")
                .grid_color(crate::colors::get_plot_grid(ui.visuals()))
                .height(ui.available_height() - 10.0)
                .custom_x_axes(x_axes)
                .x_grid_spacer(x_grid)
                .custom_y_axes(vec![
                    egui_plot::AxisHints::new_y()
                        .label(t!("plot-axis-count"))
                        .formatter(|mark, _| {
                            crate::gui::explorer::format_with_commas(mark.value.max(0.0) as u64)
                        }),
                ])
                .allow_zoom(false)
                .allow_drag(false)
                .allow_scroll(false);

            plot.show(ui, |plot_ui| {
                plot_ui.bar_chart(bar_chart);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::{
        arena::{FileArenaSnapshot, FileNode, NodeStorage, StringPool, precompute_dir_counts},
        stats::StatsChart,
    };

    #[test]
    fn test_size_distribution_empty() {
        let pool = StringPool::new();
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(vec![])),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };
        let mut chart = SizeDistributionChart::new();
        let counts = chart.compute(&snapshot);
        assert_eq!(counts, [0u64; 8]);
    }

    #[test]
    fn test_size_distribution_various_sizes() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let f1_id = pool.get_or_insert(b"f1");
        let f2_id = pool.get_or_insert(b"f2");
        let f3_id = pool.get_or_insert(b"f3");
        let f4_id = pool.get_or_insert(b"f4");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 0, 0),
            FileNode::new(f2_id, Some(0), false, false, 0, 0),
            FileNode::new(f3_id, Some(0), false, false, 0, 0),
            FileNode::new(f4_id, Some(0), false, false, 0, 0),
        ];
        nodes[1].size = 5000;
        nodes[2].size = 50000;
        nodes[3].size = 5_000_000;
        nodes[4].size = 15_000_000_000;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = SizeDistributionChart::new();
        let counts = chart.compute(&snapshot);

        assert_eq!(counts[0], 1);
        assert_eq!(counts[1], 1);
        assert_eq!(counts[2], 0);
        assert_eq!(counts[3], 1);
        assert_eq!(counts[4], 0);
        assert_eq!(counts[5], 0);
        assert_eq!(counts[6], 0);
        assert_eq!(counts[7], 1);
    }

    #[test]
    fn test_size_distribution_only_directories() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let d1_id = pool.get_or_insert(b"dir1");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(d1_id, Some(0), true, false, 0, 0),
        ];
        nodes[1].size = 5000;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = SizeDistributionChart::new();
        let counts = chart.compute(&snapshot);
        assert_eq!(counts, [0u64; 8]);
    }

    #[test]
    fn test_size_distribution_bucket_boundaries() {
        // Boundary sizes land in buckets 0, 1, 2, 7, 7 respectively.
        let sizes = [9_999u64, 10_000, 100_000, 10_000_000_000, u64::MAX];

        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let mut nodes = vec![FileNode::new(r_id, None, true, false, 0, 0)];
        for (i, &size) in sizes.iter().enumerate() {
            let f_id = pool.get_or_insert(format!("f{i}").as_bytes());
            let mut node = FileNode::new(f_id, Some(0), false, false, 0, 0);
            node.size = size;
            nodes.push(node);
        }

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = SizeDistributionChart::new();
        let counts = chart.compute(&snapshot);

        assert_eq!(counts, [1, 1, 1, 0, 0, 0, 0, 2]);
    }

    #[test]
    fn test_size_distribution_zero_and_tiny_files() {
        // Zero-size and 1-byte files both fall below every threshold: bucket 0.
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"root");
        let z_id = pool.get_or_insert(b"zero");
        let o_id = pool.get_or_insert(b"one");

        let mut nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(z_id, Some(0), false, false, 0, 0),
            FileNode::new(o_id, Some(0), false, false, 0, 0),
        ];
        nodes[1].size = 0;
        nodes[2].size = 1;

        let dir_counts = precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        let mut chart = SizeDistributionChart::new();
        let counts = chart.compute(&snapshot);

        assert_eq!(counts, [2, 0, 0, 0, 0, 0, 0, 0]);
    }
}
