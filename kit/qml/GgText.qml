// Reading text in Ark Pixel 10 at 20px, ligatures off (pixel faces can join "fi" into one glyph). Needs Qt 6.6+.
//   chrome: true    UI chrome (buttons, tabs, small text): Ark Pixel 12 at 12px
//   pixelBold: true Ark Pixel has one weight, so bold is the text drawn again 1px to the right
import QtQuick

Text {
    property bool chrome: false
    property bool pixelBold: false
    font.family: chrome ? Glowgrid.chrome : Glowgrid.pixel
    font.pixelSize: chrome ? Glowgrid.fsChrome : Glowgrid.fsBody
    font.features: { "liga": 0, "clig": 0, "calt": 0 }
    color: Glowgrid.text

    Text {
        visible: parent.pixelBold
        x: 1
        text: parent.text
        font: parent.font
        color: parent.color
    }
}
