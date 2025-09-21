use std::{fs::File, io::Write};

macro_rules! fail {
    () => {
       std::process::exit(1);
    };
    ($($s:tt)*) => {{
        eprintln!($($s)*);
        std::process::exit(1);
    }};
}

macro_rules! write_slide {
    ($file: expr, $s:expr) => {{
        if let Err(e) = $file.write($s) {
            fail!("Unable to write to a slide file. Error: {}", e.to_string())
        };
    }};
}

fn main() {
    let a: Vec<_> = std::env::args().collect();

    assert!(a.len() == 2);

    let file_path = &a[1];
    let file = std::fs::read_to_string(file_path);

    let Ok(file) = file else {
        fail!(
            "Unable to open file {}. Error: {}",
            file_path,
            file.unwrap_err().to_string()
        );
    };

    let mut slide: (usize, Option<File>) = (0, None);
    let mut in_list = false;

    for mut l in file.lines() {
        match l {
            "\\" => {
                slide.0 += 1;

                if let Some(file) = slide.1.as_mut() {
                    if in_list {
                        write_slide!(file, b"</ul>");
                    }
                    write_slide!(file, b"<tr/></table>");
                    write_slide!(file, b"</html></body>");
                };

                slide.1 = None;
            }
            _ => {
                if slide.1.is_none() {
                    slide.1 = Some({
                        let Ok(mut file) = File::create(&format!("slide_{}.html", slide.0)) else {
                            fail!("Unlucky peperoni.");
                        };
                        write_slide!(file, b"<html><body>");
                        write_slide!(file, b"<style>.bigger { font-size: 1.5em; }</style>");
                        write_slide!(
                            file,
                            b"<table align=center width=\"800\"><tr><td align=left>"
                        );
                        write_slide!(file, format!("<a href=\"slide_{}.html\">prev</a>", slide.0.saturating_sub(1)).as_bytes());
                        write_slide!(file, b"</td><td align=right>");
                        write_slide!(file, format!("<a href=\"slide_{}.html\">next</a>", slide.0 + 1).as_bytes());
                        write_slide!(file, b"</td></tr></table>");
                        write_slide!(file, b"<table align=center width=\"100\"><tr>");
                        file
                    });
                }

                let file = slide.1.as_mut().unwrap();

                if l.chars().nth(0) == Some('*') {
                    if !in_list {
                        write_slide!(file, b"<ul>");
                        in_list = true;
                    }

                    write_slide!(file, format!("<li>{}</li>", &l[1..]).as_bytes());
                } else {
                    if in_list {
                        write_slide!(file, b"</ul>");
                        in_list = false;
                    }
                if l.chars().nth(0) == Some('#') { 
                    l = &l[1..];
                    write_slide!(file, format!("<center><b><p class=\"bigger\">{}</p></b></center>", &l).as_bytes());
                 } else {
                 
                    write_slide!(file, format!("<center>{}</center>", &l).as_bytes());
                 }
                }
            }
        }
    }
}