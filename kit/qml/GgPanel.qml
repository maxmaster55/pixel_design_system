// A Glowgrid HUD panel: panel fill, a 2px grey frame and the 2px black edge line outside it. Put content inside.
//   GgPanel { width: 300; GgLabel { text: "CPU" } }
// `lit` lifts the frame (hover); `selected` turns it white-gold (focus, the current item).
import QtQuick

Item {
    id: root
    default property alias content: inner.data
    property int padding: Glowgrid.panelPad
    property bool lit: false
    property bool selected: false
    implicitWidth: inner.childrenRect.width + padding * 2
    implicitHeight: inner.childrenRect.height + padding * 2

    Rectangle {
        anchors.fill: parent; anchors.margins: -Glowgrid.edgeWidth
        color: Glowgrid.shadow
    }
    Rectangle {
        anchors.fill: parent
        color: Glowgrid.panel
        border.width: Glowgrid.frameWidth
        border.color: root.selected ? Glowgrid.focus : root.lit ? Glowgrid.frameLit : Glowgrid.frame
    }
    Item { id: inner; anchors.fill: parent; anchors.margins: root.padding }
}
