#!/usr/bin/env python3
"""Generate the Glowgrid VS Code colour theme from the Noita palette in ../../tokens.json.

    python3 generate.py            write themes/glowgrid-color-theme.json, then validate and print contrast
    python3 generate.py --check    validate the file on disk and print contrast, write nothing

One theme, no variants. In the template a value is either a literal hex colour or "$name" / "$name/AA", where
name is a palette key (a tokens.json colour in camelCase, or an ANSI colour such as brightBlue) and AA is a hex
alpha byte. Focus is the white-gold `focus` colour; gold is the one accent. Standard library only.
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
DESIGN = json.loads((HERE.parent.parent / "tokens.json").read_text())
LABEL = "Glowgrid"
THEME_FILE = "glowgrid-color-theme.json"


def camel(k):
    first, *rest = k.split("-")
    return first + "".join(p.title() for p in rest)


def palette():
    """(palette, terminal): palette maps every template key to a hex colour; terminal maps VS Code's ansi names."""
    pal = {camel(k): v["value"].lower() for k, v in DESIGN["color"].items()}
    term = {}
    for group, prefix in (("normal", ""), ("bright", "bright")):
        for name, hex6 in DESIGN["terminal"][group].items():
            term[prefix + (name.title() if prefix else name)] = hex6.lower()
    pal.update({k: v for k, v in term.items() if k.startswith("bright")})
    pal["none"] = "#00000000"
    return pal, term


COLORS = {
    # base
    "focusBorder": "$focus",
    "foreground": "$text",
    "disabledForeground": "$frameLit",
    "descriptionForeground": "$textDim",
    "errorForeground": "$brightRed",
    "icon.foreground": "$textDim",
    "selection.background": "$earth3",
    "widget.shadow": "$none",
    "widget.border": "$frame",
    "sash.hoverBorder": "$focus",
    "textLink.foreground": "$mana",
    "textLink.activeForeground": "$gold",
    "textPreformat.foreground": "$toxic",
    "textPreformat.background": "$slot",
    "textBlockQuote.background": "$wall",
    "textBlockQuote.border": "$frame",
    "textCodeBlock.background": "$void",
    "textSeparator.foreground": "$frame",
    "toolbar.hoverBackground": "$earth2",
    "toolbar.activeBackground": "$earth3",

    # editor
    "editor.background": "$void",
    "editor.foreground": "$text",
    "editorCursor.foreground": "$gold",
    "editorCursor.background": "$void",
    "editorLineNumber.foreground": "$frameLit",
    "editorLineNumber.activeForeground": "$gold",
    "editorLineNumber.dimmedForeground": "$frame",
    "editor.lineHighlightBackground": "$wall",
    "editor.lineHighlightBorder": "$none",
    "editor.selectionBackground": "$earth3",
    "editor.inactiveSelectionBackground": "$earth2",
    "editor.selectionHighlightBackground": "$earth2",
    "editor.selectionHighlightBorder": "$none",
    "editor.wordHighlightBackground": "$mana/26",
    "editor.wordHighlightStrongBackground": "$polymorph/30",
    "editor.wordHighlightTextBackground": "$mana/20",
    "editor.findMatchBackground": "$gold/66",
    "editor.findMatchBorder": "$focus",
    "editor.findMatchHighlightBackground": "$gold/30",
    "editor.findMatchHighlightBorder": "$none",
    "editor.findRangeHighlightBackground": "$slot/99",
    "editor.rangeHighlightBackground": "$slot/80",
    "editor.hoverHighlightBackground": "$mana/22",
    "editor.linkedEditingBackground": "$polymorph/26",
    "editor.foldBackground": "$slot/80",
    "editor.stackFrameHighlightBackground": "$gold/26",
    "editor.focusedStackFrameHighlightBackground": "$toxic/26",
    "editor.snippetTabstopHighlightBackground": "$earth2",
    "editor.snippetFinalTabstopHighlightBorder": "$toxic",
    "editorLink.activeForeground": "$mana",
    "editorWhitespace.foreground": "$frame",
    "editorIndentGuide.background1": "$slot",
    "editorIndentGuide.activeBackground1": "$earth3",
    "editorRuler.foreground": "$slot",
    "editorCodeLens.foreground": "$textDim",
    "editorInlayHint.foreground": "$textDim",
    "editorInlayHint.background": "$wall",
    "editorGhostText.foreground": "$textDim",
    "editorLightBulb.foreground": "$gold",
    "editorLightBulbAutoFix.foreground": "$toxic",
    "editorBracketMatch.background": "$gold/30",
    "editorBracketMatch.border": "$focus",
    "editorBracketHighlight.foreground1": "$gold",
    "editorBracketHighlight.foreground2": "$polymorph",
    "editorBracketHighlight.foreground3": "$mana",
    "editorBracketHighlight.foreground4": "$toxic",
    "editorBracketHighlight.foreground5": "$gold",
    "editorBracketHighlight.foreground6": "$brightMagenta",
    "editorBracketHighlight.unexpectedBracket.foreground": "$brightRed",
    "editorBracketPairGuide.activeBackground1": "$gold/80",
    "editorBracketPairGuide.activeBackground2": "$polymorph/80",
    "editorBracketPairGuide.activeBackground3": "$mana/80",
    "editorBracketPairGuide.activeBackground4": "$toxic/80",
    "editorBracketPairGuide.activeBackground5": "$gold/80",
    "editorBracketPairGuide.activeBackground6": "$brightMagenta/80",
    "editorBracketPairGuide.background1": "$gold/30",
    "editorBracketPairGuide.background2": "$polymorph/30",
    "editorBracketPairGuide.background3": "$mana/30",
    "editorBracketPairGuide.background4": "$toxic/30",
    "editorBracketPairGuide.background5": "$gold/30",
    "editorBracketPairGuide.background6": "$brightMagenta/30",
    "editorError.foreground": "$brightRed",
    "editorWarning.foreground": "$gold",
    "editorInfo.foreground": "$mana",
    "editorHint.foreground": "$toxic",
    "editorUnnecessaryCode.opacity": "#000000aa",

    # gutter
    "editorGutter.background": "$void",
    "editorGutter.addedBackground": "$toxic",
    "editorGutter.modifiedBackground": "$mana",
    "editorGutter.deletedBackground": "$brightRed",
    "editorGutter.foldingControlForeground": "$textDim",
    "editorGutter.commentRangeForeground": "$frameLit",

    # overview ruler and minimap
    "editorOverviewRuler.border": "$none",
    "editorOverviewRuler.background": "$void",
    "editorOverviewRuler.findMatchForeground": "$gold/cc",
    "editorOverviewRuler.selectionHighlightForeground": "$gold/aa",
    "editorOverviewRuler.wordHighlightForeground": "$mana/aa",
    "editorOverviewRuler.wordHighlightStrongForeground": "$polymorph/aa",
    "editorOverviewRuler.bracketMatchForeground": "$gold",
    "editorOverviewRuler.errorForeground": "$brightRed",
    "editorOverviewRuler.warningForeground": "$gold",
    "editorOverviewRuler.infoForeground": "$mana",
    "editorOverviewRuler.addedForeground": "$toxic/cc",
    "editorOverviewRuler.modifiedForeground": "$mana/cc",
    "editorOverviewRuler.deletedForeground": "$brightRed/cc",
    "minimap.background": "$void",
    "minimap.findMatchHighlight": "$gold",
    "minimap.selectionHighlight": "$gold",
    "minimap.selectionOccurrenceHighlight": "$gold/aa",
    "minimap.errorHighlight": "$brightRed",
    "minimap.warningHighlight": "$gold",
    "minimap.foregroundOpacity": "#000000cc",
    "minimapSlider.background": "$earth2/66",
    "minimapSlider.hoverBackground": "$earth3/88",
    "minimapSlider.activeBackground": "$gold/66",
    "minimapGutter.addedBackground": "$toxic",
    "minimapGutter.modifiedBackground": "$mana",
    "minimapGutter.deletedBackground": "$brightRed",

    # editor widgets (find, hover, suggest)
    "editorWidget.background": "$wall",
    "editorWidget.foreground": "$text",
    "editorWidget.border": "$frame",
    "editorWidget.resizeBorder": "$focus",
    "editorHoverWidget.background": "$wall",
    "editorHoverWidget.foreground": "$text",
    "editorHoverWidget.border": "$earth2",
    "editorHoverWidget.statusBarBackground": "$slot",
    "editorSuggestWidget.background": "$wall",
    "editorSuggestWidget.border": "$frame",
    "editorSuggestWidget.foreground": "$text",
    "editorSuggestWidget.highlightForeground": "$gold",
    "editorSuggestWidget.focusHighlightForeground": "$focus",
    "editorSuggestWidget.selectedBackground": "$earth2",
    "editorSuggestWidget.selectedForeground": "$text",
    "editorStickyScroll.background": "$void",
    "editorStickyScrollHover.background": "$wall",
    "editorStickyScroll.border": "$frame",
    "editorStickyScroll.shadow": "$none",
    "editorMarkerNavigation.background": "$wall",
    "editorMarkerNavigationError.background": "$brightRed",
    "editorMarkerNavigationWarning.background": "$gold",
    "editorMarkerNavigationInfo.background": "$mana",

    # peek view
    "peekView.border": "$focus",
    "peekViewTitle.background": "$slot",
    "peekViewTitleLabel.foreground": "$gold",
    "peekViewTitleDescription.foreground": "$textDim",
    "peekViewEditor.background": "$panel",
    "peekViewEditorGutter.background": "$panel",
    "peekViewEditor.matchHighlightBackground": "$gold/40",
    "peekViewEditor.matchHighlightBorder": "$none",
    "peekViewResult.background": "$wall",
    "peekViewResult.fileForeground": "$text",
    "peekViewResult.lineForeground": "$textDim",
    "peekViewResult.matchHighlightBackground": "$gold/40",
    "peekViewResult.selectionBackground": "$earth2",
    "peekViewResult.selectionForeground": "$text",

    # diff editor: added = glow-1 tint, removed = alert tint
    "diffEditor.insertedTextBackground": "$toxic/2e",
    "diffEditor.removedTextBackground": "$brightRed/33",
    "diffEditor.insertedLineBackground": "$toxic/14",
    "diffEditor.removedLineBackground": "$brightRed/18",
    "diffEditorGutter.insertedLineBackground": "$toxic/26",
    "diffEditorGutter.removedLineBackground": "$brightRed/2a",
    "diffEditorOverview.insertedForeground": "$toxic/aa",
    "diffEditorOverview.removedForeground": "$brightRed/aa",
    "diffEditor.border": "$frame",
    "diffEditor.diagonalFill": "$frame/88",
    "diffEditor.unchangedRegionBackground": "$wall",
    "diffEditor.unchangedRegionForeground": "$textDim",
    "diffEditor.unchangedCodeBackground": "$slot/66",
    "diffEditor.move.border": "$mana/88",
    "diffEditor.moveActive.border": "$mana",
    "mergeEditor.change.background": "$mana/22",
    "merge.currentHeaderBackground": "$toxic/55",
    "merge.currentContentBackground": "$toxic/22",
    "merge.incomingHeaderBackground": "$mana/55",
    "merge.incomingContentBackground": "$mana/22",
    "merge.commonHeaderBackground": "$earth3/88",
    "merge.commonContentBackground": "$earth3/44",

    # title bar, menus, command centre
    "titleBar.activeBackground": "$wall",
    "titleBar.activeForeground": "$text",
    "titleBar.inactiveBackground": "$wall",
    "titleBar.inactiveForeground": "$textDim",
    "titleBar.border": "$frame",
    "window.activeBorder": "$frame",
    "window.inactiveBorder": "$frame",
    "menubar.selectionBackground": "$earth2",
    "menubar.selectionForeground": "$gold",
    "menu.background": "$wall",
    "menu.foreground": "$text",
    "menu.selectionBackground": "$earth2",
    "menu.selectionForeground": "$gold",
    "menu.separatorBackground": "$earth2",
    "menu.border": "$frame",
    "commandCenter.background": "$panel",
    "commandCenter.foreground": "$textDim",
    "commandCenter.border": "$frame",
    "commandCenter.activeBackground": "$earth2",
    "commandCenter.activeForeground": "$gold",
    "commandCenter.activeBorder": "$focus",
    "commandCenter.inactiveBorder": "$frame",

    # activity bar
    "activityBar.background": "$wall",
    "activityBar.foreground": "$gold",
    "activityBar.inactiveForeground": "$textDim",
    "activityBar.border": "$frame",
    "activityBar.activeBorder": "$focus",
    "activityBar.activeBackground": "$slot",
    "activityBar.activeFocusBorder": "$focus",
    "activityBar.dropBorder": "$focus",
    "activityBarBadge.background": "$gold",
    "activityBarBadge.foreground": "$void",
    "activityBarTop.foreground": "$gold",
    "activityBarTop.inactiveForeground": "$textDim",
    "activityBarTop.activeBorder": "$focus",
    "activityBarTop.background": "$wall",

    # side bar
    "sideBar.background": "$wall",
    "sideBar.foreground": "$text",
    "sideBar.border": "$frame",
    "sideBar.dropBackground": "$gold/26",
    "sideBarTitle.foreground": "$gold",
    "sideBarSectionHeader.background": "$slot",
    "sideBarSectionHeader.foreground": "$textDim",
    "sideBarSectionHeader.border": "$frame",
    "sideBarStickyScroll.background": "$wall",
    "sideBarStickyScroll.border": "$frame",
    "sideBarStickyScroll.shadow": "$none",

    # lists and trees
    "list.activeSelectionBackground": "$earth2",
    "list.activeSelectionForeground": "$gold",
    "list.activeSelectionIconForeground": "$gold",
    "list.inactiveSelectionBackground": "$slot",
    "list.inactiveSelectionForeground": "$text",
    "list.hoverBackground": "$slot",
    "list.hoverForeground": "$text",
    "list.focusBackground": "$earth2",
    "list.focusForeground": "$focus",
    "list.focusOutline": "$focus",
    "list.focusAndSelectionOutline": "$focus",
    "list.inactiveFocusOutline": "$frameLit",
    "list.highlightForeground": "$gold",
    "list.focusHighlightForeground": "$focus",
    "list.dropBackground": "$gold/33",
    "list.errorForeground": "$brightRed",
    "list.warningForeground": "$gold",
    "list.invalidItemForeground": "$brightRed",
    "list.deemphasizedForeground": "$textDim",
    "list.filterMatchBackground": "$gold/30",
    "listFilterWidget.background": "$slot",
    "listFilterWidget.outline": "$gold",
    "listFilterWidget.noMatchesOutline": "$brightRed",
    "listFilterWidget.shadow": "$none",
    "tree.indentGuidesStroke": "$frame",
    "tree.inactiveIndentGuidesStroke": "$earth2",
    "tree.tableColumnsBorder": "$frame",
    "tree.tableOddRowsBackground": "$slot/80",

    # tabs: the active tab carries an accent top border, nothing rounded
    "editorGroupHeader.tabsBackground": "$wall",
    "editorGroupHeader.tabsBorder": "$frame",
    "editorGroupHeader.noTabsBackground": "$wall",
    "editorGroupHeader.border": "$frame",
    "editorGroup.border": "$frame",
    "editorGroup.dropBackground": "$gold/26",
    "editorGroup.emptyBackground": "$void",
    "editorGroup.focusedEmptyBorder": "$focus",
    "tab.activeBackground": "$void",
    "tab.activeForeground": "$gold",
    "tab.activeBorder": "$void",
    "tab.activeBorderTop": "$focus",
    "tab.selectedBackground": "$void",
    "tab.selectedForeground": "$gold",
    "tab.selectedBorderTop": "$focus",
    "tab.inactiveBackground": "$wall",
    "tab.inactiveForeground": "$textDim",
    "tab.unfocusedActiveBackground": "$void",
    "tab.unfocusedActiveForeground": "$text",
    "tab.unfocusedActiveBorder": "$void",
    "tab.unfocusedActiveBorderTop": "$frameLit",
    "tab.unfocusedInactiveBackground": "$wall",
    "tab.unfocusedInactiveForeground": "$textDim",
    "tab.hoverBackground": "$slot",
    "tab.hoverForeground": "$text",
    "tab.unfocusedHoverBackground": "$slot",
    "tab.border": "$frame",
    "tab.lastPinnedBorder": "$frameLit",
    "tab.activeModifiedBorder": "$focus",
    "tab.inactiveModifiedBorder": "$focus/88",
    "tab.unfocusedActiveModifiedBorder": "$focus/88",
    "tab.unfocusedInactiveModifiedBorder": "$focus/55",
    "tab.dragAndDropBorder": "$focus",
    "editorPane.background": "$void",

    # breadcrumbs
    "breadcrumb.background": "$void",
    "breadcrumb.foreground": "$textDim",
    "breadcrumb.focusForeground": "$focus",
    "breadcrumb.activeSelectionForeground": "$gold",
    "breadcrumbPicker.background": "$wall",

    # panel
    "panel.background": "$void",
    "panel.border": "$frame",
    "panel.dropBorder": "$focus",
    "panelTitle.activeForeground": "$gold",
    "panelTitle.activeBorder": "$focus",
    "panelTitle.inactiveForeground": "$textDim",
    "panelInput.border": "$frame",
    "panelSection.border": "$frame",
    "panelSectionHeader.background": "$slot",
    "panelSectionHeader.foreground": "$textDim",
    "panelSectionHeader.border": "$frame",
    "panelStickyScroll.background": "$void",
    "panelStickyScroll.border": "$frame",
    "panelStickyScroll.shadow": "$none",

    # integrated terminal (the ANSI colours are added from the palette below)
    "terminal.background": "$void",
    "terminal.foreground": "$text",
    "terminal.selectionBackground": "$earth2",
    "terminal.selectionForeground": "$gold",
    "terminal.inactiveSelectionBackground": "$earth2/aa",
    "terminal.border": "$frame",
    "terminal.findMatchBackground": "$gold/66",
    "terminal.findMatchBorder": "$focus",
    "terminal.findMatchHighlightBackground": "$gold/30",
    "terminal.hoverHighlightBackground": "$mana/22",
    "terminal.dropBackground": "$gold/26",
    "terminal.tab.activeBorder": "$focus",
    "terminalCursor.foreground": "$gold",
    "terminalCursor.background": "$void",
    "terminalCommandDecoration.defaultBackground": "$earth3",
    "terminalCommandDecoration.successBackground": "$toxic",
    "terminalCommandDecoration.errorBackground": "$brightRed",
    "terminalOverviewRuler.cursorForeground": "$gold",
    "terminalOverviewRuler.findMatchForeground": "$gold",
    "terminalStickyScroll.background": "$void",
    "terminalStickyScrollHover.background": "$wall",

    # status bar
    "statusBar.background": "$wall",
    "statusBar.foreground": "$textDim",
    "statusBar.border": "$frame",
    "statusBar.focusBorder": "$focus",
    "statusBar.noFolderBackground": "$wall",
    "statusBar.noFolderForeground": "$textDim",
    "statusBar.noFolderBorder": "$frame",
    "statusBar.debuggingBackground": "$gold",
    "statusBar.debuggingForeground": "$void",
    "statusBar.debuggingBorder": "$focus",
    "statusBarItem.hoverBackground": "$earth2",
    "statusBarItem.hoverForeground": "$gold",
    "statusBarItem.activeBackground": "$earth3",
    "statusBarItem.focusBorder": "$focus",
    "statusBarItem.prominentBackground": "$slot",
    "statusBarItem.prominentForeground": "$text",
    "statusBarItem.prominentHoverBackground": "$earth2",
    "statusBarItem.remoteBackground": "$gold",
    "statusBarItem.remoteForeground": "$void",
    "statusBarItem.remoteHoverBackground": "$gold",
    "statusBarItem.remoteHoverForeground": "$void",
    "statusBarItem.errorBackground": "$brightRed",
    "statusBarItem.errorForeground": "$void",
    "statusBarItem.errorHoverBackground": "$brightRed",
    "statusBarItem.errorHoverForeground": "$void",
    "statusBarItem.warningBackground": "$gold",
    "statusBarItem.warningForeground": "$void",
    "statusBarItem.warningHoverBackground": "$gold",
    "statusBarItem.warningHoverForeground": "$void",
    "statusBarItem.offlineBackground": "$brightRed",
    "statusBarItem.offlineForeground": "$void",
    "statusBarItem.compactHoverBackground": "$earth3",

    # inputs, dropdowns, checkboxes
    "input.background": "$panel",
    "input.foreground": "$text",
    "input.border": "$frame",
    "input.placeholderForeground": "$textDim",
    "inputOption.activeBackground": "$gold/40",
    "inputOption.activeBorder": "$focus",
    "inputOption.activeForeground": "$gold",
    "inputOption.hoverBackground": "$earth2",
    "inputValidation.errorBackground": "$wall",
    "inputValidation.errorForeground": "$text",
    "inputValidation.errorBorder": "$brightRed",
    "inputValidation.warningBackground": "$wall",
    "inputValidation.warningForeground": "$text",
    "inputValidation.warningBorder": "$focus",
    "inputValidation.infoBackground": "$wall",
    "inputValidation.infoForeground": "$text",
    "inputValidation.infoBorder": "$mana",
    "dropdown.background": "$panel",
    "dropdown.listBackground": "$wall",
    "dropdown.foreground": "$text",
    "dropdown.border": "$frame",
    "checkbox.background": "$panel",
    "checkbox.foreground": "$gold",
    "checkbox.border": "$frameLit",
    "checkbox.selectBackground": "$panel",
    "checkbox.selectBorder": "$focus",
    "radio.activeForeground": "$gold",
    "radio.activeBorder": "$focus",
    "radio.inactiveBorder": "$frameLit",
    "settings.headerForeground": "$gold",
    "settings.modifiedItemIndicator": "$gold",
    "settings.focusedRowBackground": "$slot",
    "settings.focusedRowBorder": "$frame",
    "settings.rowHoverBackground": "$slot",
    "settings.dropdownBackground": "$panel",
    "settings.dropdownBorder": "$frame",
    "settings.textInputBackground": "$panel",
    "settings.textInputBorder": "$frame",
    "settings.numberInputBackground": "$panel",
    "settings.numberInputBorder": "$frame",
    "settings.checkboxBackground": "$panel",
    "settings.checkboxBorder": "$frameLit",
    "settings.checkboxForeground": "$gold",
    "keybindingLabel.background": "$slot",
    "keybindingLabel.foreground": "$text",
    "keybindingLabel.border": "$frame",
    "keybindingLabel.bottomBorder": "$frameLit",

    # buttons: accent fill, ink text
    "button.background": "$gold",
    "button.foreground": "$void",
    "button.hoverBackground": "$gold",
    "button.border": "$none",
    "button.separator": "$void/66",
    "button.secondaryBackground": "$earth2",
    "button.secondaryForeground": "$text",
    "button.secondaryHoverBackground": "$earth3",
    "extensionButton.background": "$gold",
    "extensionButton.foreground": "$void",
    "extensionButton.hoverBackground": "$gold",
    "extensionButton.separator": "$void/66",
    "extensionButton.prominentBackground": "$gold",
    "extensionButton.prominentForeground": "$void",
    "extensionButton.prominentHoverBackground": "$gold",
    "extensionBadge.remoteBackground": "$gold",
    "extensionBadge.remoteForeground": "$void",
    "extensionIcon.starForeground": "$gold",
    "extensionIcon.verifiedForeground": "$mana",
    "extensionIcon.preReleaseForeground": "$polymorph",

    # scrollbars
    "scrollbar.shadow": "$none",
    "scrollbarSlider.background": "$earth2/99",
    "scrollbarSlider.hoverBackground": "$earth3/cc",
    "scrollbarSlider.activeBackground": "$gold/cc",

    # badges and progress
    "badge.background": "$gold",
    "badge.foreground": "$void",
    "progressBar.background": "$gold",

    # notifications
    "notificationCenter.border": "$frame",
    "notificationCenterHeader.background": "$slot",
    "notificationCenterHeader.foreground": "$gold",
    "notificationToast.border": "$frame",
    "notifications.background": "$wall",
    "notifications.foreground": "$text",
    "notifications.border": "$frame",
    "notificationLink.foreground": "$mana",
    "notificationsErrorIcon.foreground": "$brightRed",
    "notificationsWarningIcon.foreground": "$gold",
    "notificationsInfoIcon.foreground": "$mana",

    # quick input (command palette)
    "quickInput.background": "$wall",
    "quickInput.foreground": "$text",
    "quickInputTitle.background": "$slot",
    "quickInputList.focusBackground": "$earth2",
    "quickInputList.focusForeground": "$focus",
    "quickInputList.focusIconForeground": "$focus",
    "pickerGroup.border": "$frame",
    "pickerGroup.foreground": "$gold",

    # git decorations
    "gitDecoration.addedResourceForeground": "$toxic",
    "gitDecoration.untrackedResourceForeground": "$toxic",
    "gitDecoration.modifiedResourceForeground": "$gold",
    "gitDecoration.stageModifiedResourceForeground": "$gold",
    "gitDecoration.deletedResourceForeground": "$brightRed",
    "gitDecoration.stageDeletedResourceForeground": "$brightRed",
    "gitDecoration.renamedResourceForeground": "$mana",
    "gitDecoration.conflictingResourceForeground": "$polymorph",
    "gitDecoration.ignoredResourceForeground": "$textDim",
    "gitDecoration.submoduleResourceForeground": "$brightMagenta",
    "scmGraph.historyItemRefColor": "$gold",
    "scmGraph.historyItemRemoteRefColor": "$polymorph",
    "scmGraph.historyItemBaseRefColor": "$mana",
    "scmGraph.foreground1": "$gold",
    "scmGraph.foreground2": "$mana",
    "scmGraph.foreground3": "$polymorph",
    "scmGraph.foreground4": "$toxic",
    "scmGraph.foreground5": "$gold",

    # debug, testing, problems
    "debugToolBar.background": "$wall",
    "debugToolBar.border": "$frame",
    "debugIcon.breakpointForeground": "$brightRed",
    "debugIcon.breakpointDisabledForeground": "$frameLit",
    "debugIcon.breakpointUnverifiedForeground": "$textDim",
    "debugIcon.startForeground": "$toxic",
    "debugIcon.pauseForeground": "$gold",
    "debugIcon.stopForeground": "$brightRed",
    "debugIcon.restartForeground": "$toxic",
    "debugIcon.continueForeground": "$mana",
    "debugIcon.stepOverForeground": "$mana",
    "debugIcon.stepIntoForeground": "$mana",
    "debugIcon.stepOutForeground": "$mana",
    "debugIcon.disconnectForeground": "$brightRed",
    "debugTokenExpression.name": "$frameLit",
    "debugTokenExpression.value": "$textDim",
    "debugTokenExpression.string": "$brightCyan",
    "debugTokenExpression.number": "$toxic",
    "debugTokenExpression.boolean": "$toxic",
    "debugTokenExpression.error": "$brightRed",
    "debugConsole.errorForeground": "$brightRed",
    "debugConsole.warningForeground": "$gold",
    "debugConsole.infoForeground": "$mana",
    "debugConsole.sourceForeground": "$textDim",
    "debugConsoleInputIcon.foreground": "$gold",
    "testing.iconPassed": "$toxic",
    "testing.iconFailed": "$brightRed",
    "testing.iconErrored": "$brightRed",
    "testing.iconQueued": "$gold",
    "testing.iconUnset": "$textDim",
    "testing.iconSkipped": "$textDim",
    "testing.runAction": "$toxic",
    "problemsErrorIcon.foreground": "$brightRed",
    "problemsWarningIcon.foreground": "$gold",
    "problemsInfoIcon.foreground": "$mana",

    # welcome page, walkthroughs, charts
    "welcomePage.background": "$void",
    "welcomePage.tileBackground": "$wall",
    "welcomePage.tileHoverBackground": "$slot",
    "welcomePage.tileBorder": "$frame",
    "welcomePage.progress.background": "$slot",
    "welcomePage.progress.foreground": "$gold",
    "walkThrough.embeddedEditorBackground": "$panel",
    "charts.foreground": "$text",
    "charts.lines": "$frameLit",
    "charts.red": "$brightRed",
    "charts.green": "$toxic",
    "charts.yellow": "$gold",
    "charts.blue": "$mana",
    "charts.orange": "$gold",
    "charts.purple": "$brightMagenta",

    # symbol icons (outline, suggest, breadcrumbs)
    "symbolIcon.classForeground": "$brightMagenta",
    "symbolIcon.structForeground": "$brightMagenta",
    "symbolIcon.enumeratorForeground": "$brightMagenta",
    "symbolIcon.interfaceForeground": "$brightMagenta",
    "symbolIcon.typeParameterForeground": "$brightMagenta",
    "symbolIcon.functionForeground": "$mana",
    "symbolIcon.methodForeground": "$mana",
    "symbolIcon.constructorForeground": "$mana",
    "symbolIcon.variableForeground": "$text",
    "symbolIcon.fieldForeground": "$frameLit",
    "symbolIcon.propertyForeground": "$frameLit",
    "symbolIcon.constantForeground": "$toxic",
    "symbolIcon.enumeratorMemberForeground": "$toxic",
    "symbolIcon.numberForeground": "$toxic",
    "symbolIcon.booleanForeground": "$toxic",
    "symbolIcon.stringForeground": "$brightCyan",
    "symbolIcon.keywordForeground": "$gold",
    "symbolIcon.namespaceForeground": "$brightMagenta",
    "symbolIcon.moduleForeground": "$brightMagenta",
    "symbolIcon.packageForeground": "$brightMagenta",
    "symbolIcon.fileForeground": "$textDim",
    "symbolIcon.folderForeground": "$textDim",
}

TERMINAL_KEYS = {
    "black": "ansiBlack", "red": "ansiRed", "green": "ansiGreen", "yellow": "ansiYellow",
    "blue": "ansiBlue", "magenta": "ansiMagenta", "cyan": "ansiCyan", "white": "ansiWhite",
    "brightBlack": "ansiBrightBlack", "brightRed": "ansiBrightRed",
    "brightGreen": "ansiBrightGreen", "brightYellow": "ansiBrightYellow",
    "brightBlue": "ansiBrightBlue", "brightMagenta": "ansiBrightMagenta",
    "brightCyan": "ansiBrightCyan", "brightWhite": "ansiBrightWhite",
}


def rule(name, scopes, fg=None, style=None):
    settings = {}
    if fg is not None:
        settings["foreground"] = fg
    if style is not None:
        settings["fontStyle"] = style
    return {"name": name, "scope": scopes, "settings": settings}


TOKENS = [
    rule("Comments", [
        "comment", "punctuation.definition.comment", "string.comment",
    ], "$textDim", "italic"),
    rule("Doc comment tags", [
        "comment.block.documentation storage.type.class", "comment keyword.other.documentation",
        "storage.type.class.doxygen", "comment.block.documentation entity.name.type",
        "keyword.other.documentation.rust",
    ], "$textDim", "italic"),

    rule("Variables and plain text", [
        "variable", "variable.other", "variable.other.readwrite", "meta.definition.variable",
        "source", "support.variable", "string.unquoted.argument.shell",
    ], "$text"),
    rule("Parameters", [
        "variable.parameter", "meta.function.parameters variable.other",
        "variable.parameter.function.language.python", "variable.parameter.name.nix",
        "variable.parameter.function.nix", "variable.parameter.function.4.nix",
    ], "$text", "italic"),
    rule("Language variables (this, self, super)", [
        "variable.language", "variable.language.this", "variable.language.self.rust",
        "variable.parameter.function.language.special", "variable.language.special.self.python",
        "variable.language.special.cls.python", "keyword.other.this",
    ], "$gold", "italic"),
    rule("Members and properties", [
        "variable.other.member", "variable.other.property", "variable.other.object.property",
        "meta.object-literal.key", "support.type.property-name", "meta.attribute.python",
        "entity.name.variable.field",
    ], "$frameLit"),

    rule("Keywords", [
        "keyword", "keyword.control", "keyword.other", "storage", "storage.type", "storage.modifier",
        "keyword.operator.new", "keyword.operator.delete", "keyword.operator.sizeof",
        "keyword.operator.alignof", "keyword.operator.typeid", "keyword.operator.cast",
        "keyword.operator.expression", "keyword.operator.logical.python",
        "keyword.operator.wordlike", "keyword.operator.noexcept", "keyword.operator.word",
        "storage.type.function.python", "storage.type.class.python", "keyword.other.fn.rust",
        "storage.type.rust", "storage.modifier.mut.rust", "keyword.other.crate.rust",
        "keyword.other.nix", "keyword.other.inherit.nix", "keyword.control.shell",
        "storage.type.struct", "storage.type.enum", "storage.type.class", "storage.type.union",
        "storage.type.namespace", "storage.type.template", "storage.modifier.specifier",
    ], "$gold"),
    rule("Operators and punctuation", [
        "keyword.operator", "punctuation", "punctuation.separator", "punctuation.terminator",
        "punctuation.accessor", "meta.brace", "punctuation.section", "punctuation.definition.block",
        "keyword.operator.assignment", "keyword.operator.arithmetic", "keyword.operator.comparison",
        "keyword.operator.logical", "keyword.operator.nix", "keyword.operator.pipe.shell",
        "keyword.operator.redirect.shell", "keyword.operator.list.shell",
        "punctuation.definition.parameters", "punctuation.definition.arguments",
        "punctuation.definition.typeparameters", "punctuation.definition.attribute-selector",
    ], "$textDim"),
    rule("Preprocessor and directives", [
        "meta.preprocessor", "keyword.control.directive", "keyword.control.import",
        "punctuation.definition.directive", "keyword.other.directive", "keyword.control.at-rule",
        "meta.preprocessor.macro", "keyword.control.directive.include",
        "keyword.control.directive.define", "keyword.control.directive.conditional",
    ], "$fire"),
    rule("Macro names", [
        "entity.name.function.preprocessor", "entity.name.function.macro",
        "support.function.macro", "entity.name.function.macro.rust", "support.macro.rust",
        "meta.preprocessor.macro entity.name.function",
    ], "$brightMagenta"),

    rule("Numbers and constants", [
        "constant", "constant.numeric", "constant.language", "constant.character",
        "constant.other", "variable.other.constant", "support.constant",
        "keyword.other.unit", "constant.language.boolean", "constant.language.null",
        "constant.language.nullptr", "constant.language.python", "constant.language.nix",
        "constant.numeric.nix", "constant.language.bool.rust", "constant.numeric.decimal.rust",
        "variable.other.enummember", "constant.other.caps", "entity.name.constant",
        "constant.other.color",
    ], "$toxic"),
    rule("Strings", [
        "string", "string.quoted", "string.template", "punctuation.definition.string",
        "string.quoted.double.nix", "string.quoted.other.nix", "string.interpolated",
        "string.unquoted.heredoc", "string.quoted.docstring", "string.quoted.double.include",
        "string.quoted.other.lt-gt.include", "string.quoted.single.shell",
        "string.quoted.double.shell", "meta.embedded.assembly",
    ], "$brightCyan"),
    rule("Paths and URLs", [
        "string.unquoted.path.nix", "string.unquoted.spath.nix", "string.unquoted.url.nix",
        "constant.other.path", "string.other.link", "markup.underline.link",
        "meta.link.inline.markdown markup.underline.link", "string.regexp",
    ], "$brightBlue"),
    rule("Escapes, format placeholders and interpolation marks", [
        "constant.character.escape", "constant.other.placeholder", "constant.character.format",
        "punctuation.section.embedded", "punctuation.definition.template-expression",
        "punctuation.definition.interpolation", "meta.interpolation punctuation",
        "punctuation.section.interpolation", "constant.character.format.placeholder",
        "punctuation.definition.variable.shell", "keyword.operator.expansion.shell",
        "punctuation.section.embedded.begin.nix", "punctuation.section.embedded.end.nix",
    ], "$gold"),
    rule("Interpolated code is code again", [
        "meta.embedded", "meta.interpolation", "meta.template.expression",
        "meta.embedded.line", "source.nix meta.embedded",
    ], "$text"),

    rule("Functions and methods", [
        "entity.name.function", "support.function", "meta.function-call entity.name.function",
        "meta.function-call.generic", "entity.name.function.call", "entity.name.function.member",
        "entity.name.function.definition", "support.function.builtin", "entity.name.method",
        "meta.method-call entity.name.function", "entity.name.function.rust",
        "support.function.builtin.nix", "entity.name.function.nix", "support.function.magic.python",
        "entity.name.command", "entity.name.function.shell",
        "support.function.builtin.shell", "entity.name.command.shell", "variable.function",
        "entity.name.operator",
    ], "$brightBlue"),
    rule("Types, classes, structs, enums", [
        "entity.name.type", "entity.name.class", "entity.name.struct", "entity.name.enum",
        "entity.name.union", "support.class", "support.type", "entity.other.inherited-class",
        "entity.name.type.class", "entity.name.type.struct", "entity.name.type.enum",
        "entity.name.type.alias", "entity.name.type.rust", "support.type.python",
        "meta.type.annotation entity.name", "entity.name.type.template",
        "entity.name.type.class.templated", "support.type.exception.python",
    ], "$brightMagenta"),
    rule("Built-in types, traits, interfaces, namespaces, type parameters", [
        "storage.type.built-in", "storage.type.primitive", "support.type.primitive",
        "support.type.builtin", "keyword.other.type", "storage.type.built-in.primitive",
        "entity.name.type.numeric.rust", "entity.name.type.primitive.rust",
        "entity.name.type.interface", "entity.name.type.trait", "entity.name.namespace",
        "entity.name.scope-resolution", "entity.name.type.namespace", "entity.name.module",
        "entity.name.type.parameter", "entity.name.type.module", "storage.type.cs",
        "support.type.posix-reserved", "storage.type.integral", "storage.type.floating",
        "storage.type.language", "entity.name.lifetime.rust", "punctuation.definition.lifetime.rust",
    ], "$brightMagenta"),
    rule("Decorators, attributes, annotations", [
        "meta.decorator", "punctuation.decorator", "entity.name.function.decorator.python",
        "meta.attribute.rust", "punctuation.definition.attribute", "meta.annotation",
        "storage.type.annotation", "punctuation.definition.annotation",
        "support.other.attribute", "entity.other.attribute.cpp",
    ], "$brightMagenta", "italic"),

    rule("Tags", ["entity.name.tag", "punctuation.definition.tag"], "$gold"),
    rule("Attribute names", [
        "entity.other.attribute-name", "entity.other.attribute-name.multipart.nix",
        "entity.other.attribute-name.single.nix", "variable.other.assignment.shell",
        "variable.other.normal.shell", "variable.other.special.shell",
        "variable.other.positional.shell", "variable.other.bracket.shell",
    ], "$frameLit"),

    rule("JSON, YAML and TOML keys", [
        "support.type.property-name.json", "string.json support.type.property-name",
        "entity.name.tag.yaml", "support.type.property-name.toml",
        "entity.name.tag.toml", "support.type.property-name.table.toml",
        "punctuation.support.type.property-name",
    ], "$brightBlue"),
    rule("Markdown headings", [
        "markup.heading", "entity.name.section", "punctuation.definition.heading",
        "markup.heading.setext",
    ], "$gold", "bold"),
    rule("Markdown bold", ["markup.bold", "punctuation.definition.bold"], "$fire", "bold"),
    rule("Markdown italic", ["markup.italic", "punctuation.definition.italic"], "$brightMagenta", "italic"),
    rule("Markdown strikethrough", ["markup.strikethrough"], "$textDim", "strikethrough"),
    rule("Markdown inline and fenced code", [
        "markup.inline.raw", "markup.fenced_code.block", "markup.raw.block",
        "punctuation.definition.raw", "fenced_code.block.language",
    ], "$toxic"),
    rule("Markdown quotes", ["markup.quote", "punctuation.definition.quote"], "$textDim", "italic"),
    rule("Markdown lists and rules", [
        "punctuation.definition.list", "beginning.punctuation.definition.list",
        "meta.separator.markdown",
    ], "$fire"),
    rule("Markdown link text", [
        "string.other.link.title", "string.other.link.description", "meta.link.reference",
        "constant.other.reference.link",
    ], "$brightBlue"),

    rule("Diff: added", ["markup.inserted", "punctuation.definition.inserted"], "$toxic"),
    rule("Diff: removed", ["markup.deleted", "punctuation.definition.deleted"], "$brightRed"),
    rule("Diff: changed", ["markup.changed", "punctuation.definition.changed"], "$gold"),
    rule("Diff: headers", ["meta.diff", "meta.diff.header", "meta.diff.range"], "$brightBlue"),

    rule("Invalid and deprecated", ["invalid", "invalid.illegal"], "$brightRed"),
    rule("Deprecated", ["invalid.deprecated"], "$brightRed", "strikethrough"),

    rule("Token info", ["token.info-token"], "$brightBlue"),
    rule("Token warn", ["token.warn-token"], "$gold"),
    rule("Token error", ["token.error-token"], "$brightRed"),
    rule("Token debug", ["token.debug-token"], "$brightMagenta"),
]

SEMANTIC = {
    "comment": {"foreground": "$textDim", "italic": True},
    "keyword": "$gold",
    "number": "$toxic",
    "boolean": "$toxic",
    "string": "$brightCyan",
    "regexp": "$brightBlue",
    "operator": "$textDim",
    "variable": "$text",
    "variable.constant": "$toxic",
    "variable.defaultLibrary": "$brightMagenta",
    "variable.global": "$text",
    "parameter": {"foreground": "$text", "italic": True},
    "property": "$frameLit",
    "enumMember": "$toxic",
    "const": "$toxic",
    "constant": "$toxic",
    "function": "$brightBlue",
    "method": "$brightBlue",
    "function.defaultLibrary": "$brightBlue",
    "macro": "$brightMagenta",
    "decorator": {"foreground": "$brightMagenta", "italic": True},
    "attribute": {"foreground": "$brightMagenta", "italic": True},
    "type": "$brightMagenta",
    "class": "$brightMagenta",
    "struct": "$brightMagenta",
    "enum": "$brightMagenta",
    "union": "$brightMagenta",
    "typeAlias": "$brightMagenta",
    "type.defaultLibrary": "$brightMagenta",
    "builtinType": "$brightMagenta",
    "interface": "$brightMagenta",
    "trait": "$brightMagenta",
    "typeParameter": "$brightMagenta",
    "templateParameter": "$brightMagenta",
    "concept": "$brightMagenta",
    "namespace": "$brightMagenta",
    "module": "$brightMagenta",
    "lifetime": {"foreground": "$brightMagenta", "italic": True},
    "selfKeyword": {"foreground": "$gold", "italic": True},
    "selfTypeKeyword": "$brightMagenta",
    "label": "$fire",
    "formatSpecifier": "$gold",
    "escapeSequence": "$gold",
    "unresolvedReference": "$brightRed",
    "*.deprecated": {"strikethrough": True},
}

HEX = re.compile(r"^#(?:[0-9a-f]{6}|[0-9a-f]{8})$")
REF = re.compile(r"^\$([A-Za-z0-9]+)(?:/([0-9a-f]{2}))?$")


def resolve(value, pal):
    """Turn "$name" or "$name/AA" into a hex colour; pass anything else through."""
    if isinstance(value, dict):
        return {k: resolve(v, pal) for k, v in value.items()}
    if isinstance(value, list):
        return [resolve(v, pal) for v in value]
    if not isinstance(value, str) or not value.startswith("$"):
        return value
    m = REF.match(value)
    if not m:
        raise SystemExit(f"bad colour reference: {value!r}")
    name, alpha = m.groups()
    if name not in pal:
        raise SystemExit(f"unknown palette key: {name!r}")
    colour = pal[name]
    if alpha:
        if len(colour) != 7:
            raise SystemExit(f"cannot add alpha to {name!r} ({colour})")
        colour += alpha
    return colour


def build():
    pal, term = palette()
    colors = resolve(COLORS, pal)
    for name, vs in TERMINAL_KEYS.items():
        colors["terminal." + vs] = term[name]
    return {
        "$schema": "vscode://schemas/color-theme",
        "name": LABEL,
        "type": "dark",
        "semanticHighlighting": True,
        "colors": colors,
        "tokenColors": [
            {"name": r["name"], "scope": r["scope"], "settings": resolve(r["settings"], pal)}
            for r in TOKENS
        ],
        "semanticTokenColors": resolve(SEMANTIC, pal),
    }, pal


# ---- validation and contrast ------------------------------------------------------------

def luminance(hex6):
    def lin(c):
        c /= 255
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (int(hex6[i:i + 2], 16) for i in (1, 3, 5))
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def contrast(a, b):
    la, lb = sorted((luminance(a[:7]), luminance(b[:7])), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def colours_in(theme):
    """Yield (where, colour) for every colour value in a theme."""
    for k, v in theme["colors"].items():
        yield f"colors.{k}", v
    for r in theme["tokenColors"]:
        if "foreground" in r["settings"]:
            yield f"tokenColors[{r['name']}]", r["settings"]["foreground"]
    for k, v in theme["semanticTokenColors"].items():
        if isinstance(v, str):
            yield f"semanticTokenColors.{k}", v
        elif "foreground" in v:
            yield f"semanticTokenColors.{k}", v["foreground"]


# (label, palette key, minimum ratio against the editor background)
CHECKS = [
    ("body text (editor.foreground)", "text", 7.0),
    ("keywords (gold)", "gold", 4.5),
    ("numbers, constants (toxic)", "toxic", 4.5),
    ("strings (bright cyan)", "brightCyan", 4.5),
    ("functions (bright blue)", "brightBlue", 4.5),
    ("types, namespaces (bright magenta)", "brightMagenta", 4.5),
    ("comments, operators (text-dim)", "textDim", 4.5),
    ("properties, attribute names (frame-lit)", "frameLit", 4.5),
    ("preprocessor (fire)", "fire", 4.5),
    ("errors (bright red)", "brightRed", 4.5),
]


def check(theme, pal):
    problems = []
    for where, colour in colours_in(theme):
        if not isinstance(colour, str) or not HEX.match(colour):
            problems.append(f"{where} is not a hex colour: {colour!r}")
    bg = theme["colors"]["editor.background"]
    rows = []
    for label, name, minimum in CHECKS:
        ratio = contrast(pal[name], bg)
        rows.append((label, pal[name], ratio, minimum))
        if ratio < minimum:
            problems.append(f"{label} {pal[name]} is {ratio:.2f}:1, needs {minimum}:1")
    # every syntax colour actually used, not only the named ones above
    for where, colour in colours_in(theme):
        if where.startswith("colors."):
            continue
        ratio = contrast(colour, bg)
        if ratio < 4.5:
            problems.append(f"{where} {colour} is {ratio:.2f}:1 on {bg}")
    # void ink on the gold fill (buttons, badges)
    for fill in ("button.background", "button.hoverBackground", "badge.background"):
        ratio = contrast(theme["colors"]["button.foreground"], theme["colors"][fill])
        rows.append((f"ink on {fill}", theme["colors"][fill], ratio, 4.5))
        if ratio < 4.5:
            problems.append(f"ink on {fill} is {ratio:.2f}:1")
    return rows, problems


def main():
    write = "--check" not in sys.argv[1:]
    out = HERE / "themes"
    path = out / THEME_FILE
    theme, pal = build()
    problems = []
    text = json.dumps(theme, indent=2) + "\n"
    if write:
        out.mkdir(exist_ok=True)
        path.write_text(text)
    elif not path.exists() or path.read_text() != text:
        problems.append(f"{path.name} is missing or differs from the template; run generate.py")
    if path.exists():
        theme = json.loads(path.read_text())  # check what is on disk
    rows, p = check(theme, pal)
    problems += p

    # package.json must list exactly this file as the one dark theme
    pkg = json.loads((HERE / "package.json").read_text())
    listed = pkg["contributes"]["themes"]
    if [(t["label"], t["uiTheme"], t["path"]) for t in listed] != [(LABEL, "vs-dark", f"./themes/{THEME_FILE}")]:
        problems.append("package.json must list exactly the one Glowgrid theme as vs-dark")

    print(f"\n{LABEL}  (on {pal['void']})")
    for label, colour, ratio, minimum in rows:
        flag = "ok" if ratio >= minimum else "FAIL"
        print(f"  {label:42s} {colour:9s} {ratio:5.2f}:1  (min {minimum}) {flag}")
    if problems:
        print("\nPROBLEMS:")
        for p in problems:
            print("  " + p)
        sys.exit(1)
    print("\nall checks passed" + (" (file written)" if write else " (file on disk matches the template)"))


if __name__ == "__main__":
    main()
