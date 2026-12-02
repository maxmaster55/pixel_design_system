GLOWGRID FONTS
==============
The three pixel typefaces of the Glowgrid language. None were generated: they are
existing open-source fonts from Google Fonts. Every word is pixel type.

  Role                                   Font            Folder         Sizes
  -------------------------------------  --------------  -------------  -------------
  Every word: body, buttons, titles      Pixelify Sans   PixelifySans/  16, 32, 64 px
  Numbers, code, hostnames, dates        VT323           VT323/         20 px
  Tiny upper-case labels                 Silkscreen      Silkscreen/    8 or 16 px

  Turn ligatures off wherever these are used (CSS: font-variant-ligatures: none):
  Pixelify Sans joins "fi" into one glyph that reads as "A".

INSTALL
  Windows: select the .ttf files > right-click > Install (or "Install for all users").
  macOS:   double-click each .ttf > Install Font (Font Book).
  Linux:   copy to ~/.local/share/fonts/ then run: fc-cache -f

  Install the static .ttf files in each folder. The variable/ subfolder holds
  the original variable font (all weights in one file) for apps that support
  it; don't install both versions of the same family at once.

LICENSE
  All three fonts are licensed under the SIL Open Font License 1.1 (OFL.txt in
  each folder): free to use in personal and commercial work, embed and bundle;
  you may not sell the fonts by themselves.
  Sources: github.com/google/fonts (ofl/pixelifysans, ofl/silkscreen, ofl/vt323).
  Static weights were cut from the official variable fonts with fontTools; the
  outlines are unchanged.
