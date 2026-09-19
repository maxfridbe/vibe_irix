# Bundled fonts

Liberation Fonts 2.1.0, unmodified TrueType files from the container's
`/usr/share/fonts/truetype/liberation` package. Each family includes Regular,
Bold, Italic and BoldItalic.

- Liberation Sans: substitute for the Helvetica/Arial style used in workstation UI.
- Liberation Serif: substitute for Times-style text.
- Liberation Mono: substitute for Courier-style fixed-width text.

These are stylistic substitutes, not original SGI fonts or exact replacements
for IRIX bitmap Screen fonts. They scale with the vector interface.

Upstream: https://github.com/liberationfonts/liberation-fonts
License and attribution: [LICENSE.txt](LICENSE.txt), SIL Open Font License 1.1.
The license is shipped in the embedded assets alongside the fonts.

Desktop Settings selects the UI family. Bold labels and bold-italic titles
follow the selection. Jot and Winterm use Mono. SVGs can request the Liberation
family names or the generic sans-serif, serif and monospace families. Existing
egui fallback fonts remain available for symbols outside Liberation's coverage.
