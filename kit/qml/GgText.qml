// Tiny5 body text with ligatures off (pixel faces can join "fi" into one glyph). Needs Qt 6.6+.
import QtQuick

Text {
    font.family: Glowgrid.pixel
    font.pixelSize: Glowgrid.fsBody
    font.features: { "liga": 0, "clig": 0, "calt": 0 }
    color: Glowgrid.text
}
