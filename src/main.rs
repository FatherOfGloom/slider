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

const HTML_HEAD: &'static [u8] = b"\
    <head><style>\
    ul {\
        text-align: left;\
        padding-left: 20px;\
        margin: 2px 0;\
        width: fit-content;\
    }\
    li {\
        list-style-position: outside;\
        line-height: 1.5;\
        margin: 1px 0;\
    }\
    html {\
        font-size: 20px;\
    }\
    .center-container {\
        display: flex;\
        justify-content: center;\
        margin: 0;\
        padding: 20px;\
    }\
    body {\
        background-color: #080809;\
        color: rgb(240, 240, 240);\
    }\
    .content-block {\
        text-align: left;\
        line-height: 1.2;\
    }\
    .text-line {\
        margin: 1px 0;\
        white-space: nowrap;\
    }\
    .big {\
        font-size: 24px;\
    }\
    .dark-button {\
        background-color: #333;\
        color: #eee;\
        border: none;\
        padding: 10px 20px;\
        border-radius: 5px;\
        cursor: pointer;\
        font-size: 16px;\
        transition: background-color 0.3s ease, transform 0.2s ease;\
    }\
    .dark-button:hover {\
        background-color: #555;\
    }\
    .dark-button:active {\
        background-color: #222;\
    }\
    </style></head>";

const HTML_TEXT_LINE_OPEN: &'static [u8] = b"<div class=\"text-line\">";
const HTML_TEXT_LINE_CLOSE: &'static [u8] = b"</div>";
const HTML_TEXT_LINE_BIG_OPEN: &'static [u8] = b"<div class=\"text-line big\">";
const HTML_TEXT_LINE_BIG_CLOSE: &'static [u8] = b"</div>";
const HTML_CONTAINER_OPEN: &'static [u8] = b"<div class=\"center-container\"><div class=\"content-block\">";
const HTML_CONTAINER_CLOSE: &'static [u8] = b"</div></div>";
const HTML_LIST_OPEN: &'static [u8] = b"<ul>"; 
const HTML_LIST_CLOSE: &'static [u8] = b"</ul>"; 

fn main() {
    let a: Vec<_> = std::env::args().collect();

    if a.len() != 2 {
        fail!("Usage: slider [path-to-text-file]");
    }

    let file_path = &a[1];
    let file = std::fs::read_to_string(file_path);

    let Ok(file) = file else {
        fail!(
            "Unable to open file '{}'. Error: {}",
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
                        write_slide!(file, HTML_LIST_CLOSE);
                        in_list = false;
                    }

                    write_slide!(file, HTML_CONTAINER_CLOSE);
                    write_slide!(file, b"</body></html>");
                };

                slide.1 = None;
            }
            _ => {
                if slide.1.is_none() {
                    slide.1 = Some({
                        let Ok(mut file) = File::create(&format!("slide_{}.html", slide.0)) else {
                            fail!("Unlucky peperoni.");
                        };

                        write_slide!(file, b"<!DOCTYPE html>");
                        write_slide!(file, b"<html>");
                        write_slide!(file, HTML_HEAD);
                        write_slide!(file, b"<body>");
                        write_slide!(file, b"<div class=\"center-container\"><table align=center width=\"1000\"><tr><td align=left>");
                        write_slide!(file, format!("<button class=\"dark-button\" onclick=\"location.href='slide_{}.html'\" type=\"button\">prev</button>", slide.0.saturating_sub(1)).as_bytes());
                        write_slide!(file, b"</td><td align=right>");
                        write_slide!(file, format!("<button class=\"dark-button\" onclick=\"location.href='slide_{}.html'\" type=\"button\">next</button>", slide.0 + 1).as_bytes());
                        write_slide!(file, b"</td></tr></table></div>");
                        write_slide!(file, HTML_CONTAINER_OPEN);
                        file
                    });
                }

                let file = slide.1.as_mut().unwrap();

                if l.chars().nth(0) == Some('*') {
                    if !in_list {
                        write_slide!(file, HTML_LIST_OPEN);
                        in_list = true;
                    }

                    write_slide!(file, format!("<li>{}</li>", &l[1..]).as_bytes());
                } else {
                    if in_list {
                        write_slide!(file, HTML_LIST_CLOSE);
                        in_list = false;
                    }

                    if l.chars().nth(0) == Some('#') {
                        l = &l[1..];
                        write_slide!(file, HTML_TEXT_LINE_BIG_OPEN);
                        write_slide!(file, l.as_bytes());
                        write_slide!(file, HTML_TEXT_LINE_BIG_CLOSE);
                    } else {
                        write_slide!(file, HTML_TEXT_LINE_OPEN);
                        write_slide!(file, l.as_bytes());
                        write_slide!(file, HTML_TEXT_LINE_CLOSE);
                    }
                }
            }
        }
    }

    if slide.1.is_some() {
        let file = slide.1.as_mut().unwrap();

        if in_list {
            write_slide!(file, HTML_LIST_CLOSE);
        }

        write_slide!(file, HTML_CONTAINER_CLOSE);
        write_slide!(file, b"</body></html>");
    }
}