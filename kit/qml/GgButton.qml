// A framed slot button. Hover lights the frame and hops it 2px; press sinks it 2px; focus turns the frame white-gold.
//   GgButton { text: "Save"; primary: true; onClicked: save() }
import QtQuick

Item {
    id: root
    property string text: ""
    property bool primary: false
    signal clicked()
    implicitWidth: lbl.implicitWidth + 28
    implicitHeight: 32
    activeFocusOnTab: true
    Keys.onReturnPressed: root.clicked()
    Keys.onSpacePressed: root.clicked()

    Rectangle {
        y: area.pressed ? 2 : area.containsMouse ? -2 : 0
        width: parent.width; height: parent.height
        color: root.primary ? Glowgrid.gold : Glowgrid.slot
        border.width: Glowgrid.frameWidth
        border.color: root.activeFocus ? Glowgrid.focus : area.containsMouse ? Glowgrid.frameLit : root.primary ? Glowgrid.gold : Glowgrid.frame
        GgText {
            id: lbl
            anchors.centerIn: parent
            text: root.text
            font.weight: root.primary ? Font.DemiBold : Font.Normal
            color: root.primary ? Glowgrid.voidColor : Glowgrid.text
        }
    }
    MouseArea { id: area; anchors.fill: parent; hoverEnabled: true; onClicked: { root.forceActiveFocus(); root.clicked(); } }
}
