import QtQuick
import org.kde.wallforge 1.0

Item {
    id: root
    anchors.fill: parent

    readonly property string videoPath: wallpaper.configuration.VideoPath || ""
    readonly property int fps: wallpaper.configuration.Fps || 30
    readonly property bool muted: wallpaper.configuration.Muted !== false

    WallforgeVideo {
        anchors.fill: parent
        source: root.videoPath ? "file://" + root.videoPath : ""
        fps: root.fps
        muted: root.muted
        playing: !FullscreenMonitor.fullscreen && !WallforgeControl.paused
    }

    Connections {
        target: WallforgeControl
        function onPlaybackError(message) {
            console.warn("wallforge playback error:", message)
            WallforgeControl.restoreFallbackWallpaper()
        }
    }
}
