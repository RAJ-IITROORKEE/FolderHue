; FoldRune installer hooks (Tauri NSIS bundler).
;
; Adds "Customize with FoldRune" to the right-click menu of folders for the
; current user only (HKCU, no administrator rights), and removes exactly those
; keys again on uninstall. On Windows 11 classic entries like this one appear
; under "Show more options".
;
; Uninstalling does not change folders that were customized; use
; "Remove FoldRune icon" in the app for that before uninstalling.

!define FOLDRUNE_VERB_FOLDER "Software\Classes\Directory\shell\FoldRune"
!define FOLDRUNE_VERB_BACKGROUND "Software\Classes\Directory\Background\shell\FoldRune"

!macro NSIS_HOOK_POSTINSTALL
  ; Right-click on a folder: %1 is that folder.
  WriteRegStr HKCU "${FOLDRUNE_VERB_FOLDER}" "" "Customize with FoldRune"
  WriteRegStr HKCU "${FOLDRUNE_VERB_FOLDER}" "Icon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr HKCU "${FOLDRUNE_VERB_FOLDER}\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%1$\""

  ; Right-click on the empty area inside a folder: %V is the open folder.
  WriteRegStr HKCU "${FOLDRUNE_VERB_BACKGROUND}" "" "Customize this folder with FoldRune"
  WriteRegStr HKCU "${FOLDRUNE_VERB_BACKGROUND}" "Icon" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\""
  WriteRegStr HKCU "${FOLDRUNE_VERB_BACKGROUND}\command" "" "$\"$INSTDIR\${MAINBINARYNAME}.exe$\" $\"%V$\""
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey HKCU "${FOLDRUNE_VERB_FOLDER}"
  DeleteRegKey HKCU "${FOLDRUNE_VERB_BACKGROUND}"
!macroend
