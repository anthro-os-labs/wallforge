function anyFullscreenWindow() {
    const windows = workspace.windowList ? workspace.windowList() : workspace.clientList();
    for (let i = 0; i < windows.length; ++i) {
        if (windows[i].fullScreen) return true;
    }
    return false;
}

function report() {
    callDBus("org.kde.Wallforge", "/wallforge",
             "org.kde.Wallforge.Fullscreen", "setFullscreen",
             anyFullscreenWindow());
}

workspace.windowAdded.connect(report);
workspace.windowRemoved.connect(report);
workspace.windowActivated.connect(report);

if (workspace.windowFullScreenChanged) {
    workspace.windowFullScreenChanged.connect(report);
}

report();
