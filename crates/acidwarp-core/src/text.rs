pub fn command_summary_text() -> &'static str {
    "\n\n*** SUMMARY OF OPTIONS ***\n\n\
Execute this program with any of the following arguments from the command line:\n\
\nd<n> = Set delay after each picture, where <n> is a number of seconds to pause.\n\
p<n> = Set a specific palette, where <n> is the palette number 0 - 8\n\
   w = Print info on building \"The Warper\".\n\
   ? = Print Help and Explaination info.\n"
}

pub fn help_text() -> &'static str {
    "\nWHAT IS ACID WARP?\n\n\
Acid Warp generates animated math-art frames using integer lookup table math.\n\
This reimplementation preserves legacy command semantics and deterministic output.\n"
}

pub fn warper_text() -> &'static str {
    "\nTHE WARPER\n\n\
Original project documentation describes a DIY monitor projection setup.\n"
}