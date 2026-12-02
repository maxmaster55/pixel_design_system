// Run with:  qml kit/qml/Demo.qml     (or qmlscene)
import QtQuick

Rectangle {
    width: 420; height: 300
    color: Glowgrid.voidColor
    Column {
        anchors.centerIn: parent
        spacing: 18
        GgPanel {
            width: 340; height: 150
            Column {
                spacing: 10
                GgText { text: "Connected"; chrome: true; pixelBold: true; font.pixelSize: Glowgrid.fsTitle }
                Row { spacing: 12; GgLabel { text: "Address" } GgValue { text: "100.84.12.7" } }
                Row {
                    spacing: 14
                    GgSwitch { checked: true }
                    GgCells { value: 0.62; anchors.verticalCenter: parent.verticalCenter }
                    GgIcon { bits: ["0001000", "0011100", "0101010", "0001000", "0001000", "0001000", "0001000"]; color: Glowgrid.gold; anchors.verticalCenter: parent.verticalCenter }
                }
            }
        }
        Row { spacing: 14; GgButton { text: "Primary"; primary: true } GgButton { text: "Default" } }
    }
}
