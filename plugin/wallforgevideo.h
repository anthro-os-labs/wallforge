#pragma once

#include <QQuickItem>
#include <QMediaPlayer>
#include <QAudioOutput>
#include <QVideoSink>
#include <QVideoFrame>
#include <QTimer>
#include <QUrl>

class WallforgeVideo : public QQuickItem {
    Q_OBJECT
    Q_PROPERTY(QUrl source READ source WRITE setSource NOTIFY sourceChanged)
    Q_PROPERTY(bool playing READ playing WRITE setPlaying NOTIFY playingChanged)
    Q_PROPERTY(int fps READ fps WRITE setFps NOTIFY fpsChanged)
    Q_PROPERTY(bool muted READ muted WRITE setMuted NOTIFY mutedChanged)

public:
    explicit WallforgeVideo(QQuickItem *parent = nullptr);
    QUrl source() const;
    bool playing() const;
    int fps() const;
    bool muted() const;

public slots:
    void setSource(const QUrl &source);
    void setPlaying(bool playing);
    void setFps(int fps);
    void setMuted(bool muted);

signals:
    void sourceChanged();
    void playingChanged();
    void fpsChanged();
    void mutedChanged();
    void playbackError(const QString &message);

protected:
    QSGNode *updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *data) override;

private:
    void applySource();

    QMediaPlayer m_player;
    QAudioOutput m_audio;
    QVideoSink m_sink;
    QVideoFrame m_frame;
    QTimer m_frameTimer;
    QUrl m_source;
    bool m_playing = true;
    int m_fps = 30;
    bool m_muted = true;
    bool m_hasNewFrame = false;
};
