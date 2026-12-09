use std::time::Duration;

#[derive(Clone)]
pub struct LyricLine {
    pub time: Duration,
    pub text: String,
}

pub fn parse_lrc(content: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();

    for line in content.lines() {
        let Some((timestamp, text)) = line.split_once(']') else {
            continue;
        };

        let Some(timestamp) = timestamp.strip_prefix('[') else {
            continue;
        };

        let parts: Vec<&str> = timestamp.split(':').collect();

        let (minutes, seconds) = match parts.as_slice() {
            [minutes, seconds] => {
                let Ok(minutes) = minutes.parse::<u64>() else {
                    continue;
                };

                let Ok(seconds) = seconds.parse::<f64>() else {
                    continue;
                };

                (minutes, seconds)
            }

            [minutes, seconds, centiseconds] => {
                let Ok(minutes) = minutes.parse::<u64>() else {
                    continue;
                };

                let Ok(seconds) = seconds.parse::<u64>() else {
                    continue;
                };

                let Ok(centiseconds) = centiseconds.parse::<u64>() else {
                    continue;
                };

                (minutes, seconds as f64 + centiseconds as f64 / 100.0)
            }

            _ => continue,
        };

        let total_seconds = minutes as f64 * 60.0 + seconds;

        lines.push(LyricLine {
            time: Duration::from_secs_f64(total_seconds),
            text: text.trim().to_string(),
        });
    }

    lines.sort_by_key(|line| line.time);

    lines
}
