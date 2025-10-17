use crate::error::MktempError;
use rand::Rng;

pub struct Template {
    prefix: String,
    x_count: usize,
    suffix: String,
}

impl Template {
    pub fn parse(template_str: &str, suffix: &str) -> Result<Self, MktempError> {
        // Find the last consecutive sequence of X's
        let chars: Vec<char> = template_str.chars().collect();
        let mut max_x_start = None;
        let mut max_x_count = 0;
        let mut current_x_start = None;
        let mut current_x_count = 0;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == 'X' {
                if current_x_start.is_none() {
                    current_x_start = Some(i);
                    current_x_count = 1;
                } else {
                    current_x_count += 1;
                }
            } else {
                if current_x_count > 0 {
                    max_x_start = current_x_start;
                    max_x_count = current_x_count;
                    current_x_start = None;
                    current_x_count = 0;
                }
            }
        }

        // Check if X's extend to the end
        if current_x_count > 0 {
            max_x_start = current_x_start;
            max_x_count = current_x_count;
        }

        if max_x_count < 3 {
            return Err(MktempError::InvalidTemplate(
                "template must contain at least 3 consecutive X's".to_string(),
            ));
        }

        let x_start = max_x_start.unwrap();
        let x_end = x_start + max_x_count;

        let prefix = chars[..x_start].iter().collect();
        let template_suffix: String = chars[x_end..].iter().collect();

        // Combine template suffix with user-provided suffix
        let combined_suffix = format!("{}{}", template_suffix, suffix);

        Ok(Template {
            prefix,
            x_count: max_x_count,
            suffix: combined_suffix,
        })
    }

    pub fn generate_name(&self) -> String {
        let mut rng = rand::rng();
        let random_chars: String = (0..self.x_count)
            .map(|_| {
                let idx = rng.random_range(0..62);
                match idx {
                    0..=9 => (b'0' + idx) as char,
                    10..=35 => (b'a' + idx - 10) as char,
                    36..=61 => (b'A' + idx - 36) as char,
                    _ => unreachable!(),
                }
            })
            .collect();

        format!("{}{}{}", self.prefix, random_chars, self.suffix)
    }
}
