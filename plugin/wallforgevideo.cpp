#include "wallforgevideo.h"
#include <QSGSimpleTextureNode>
#include <QQuickWindow>

WallforgeVideo::WallforgeVideo(QQuickItem *parent) : QQuickItem(parent) {
    setFlag(ItemHasContents, true);
    m_player.setAudioOutput(&m_audio);
    m_player.setVideoSink(&m_sink);
    m_player.setLoops(QMediaPlayer::Infinite);

    connect(&m_player, &QMediaPlayer::errorOccurred, this,
        [this](QMediaPlayer::Error, const QString &message) {
            emit playbackError(message.isEmpty() ? QStringLiteral("video playback failed") : message);
        });

    connect(&m_sink, &QVideoSink::videoFrameChanged, this, [this](const QVideoFrame &frame) {
        if (frame.isValid()) {
            m_frame = frame;
            m_hasNewFrame = true;
        }
    });

    m_frameTimer.setTimerType(Qt::CoarseTimer);
    connect(&m_frameTimer, &QTimer::timeout, this, [this] {
        if (m_hasNewFrame && m_playing) {
            m_hasNewFrame = false;
            update();
        }
    });
    m_frameTimer.start(1000 / qBound(1, m_fps, 60));
}

QUrl WallforgeVideo::source() const { return m_source; }
bool WallforgeVideo::playing() const { return m_playing; }
int WallforgeVideo::fps() const { return m_fps; }
bool WallforgeVideo::muted() const { return m_muted; }

void WallforgeVideo::setSource(const QUrl &source) {
    if (m_source == source) return;
    m_source = source;
    emit sourceChanged();
    applySource();
}

void WallforgeVideo::setPlaying(bool playing) {
    if (m_playing == playing) return;
    m_playing = playing;
    emit playingChanged();
    if (m_source.isEmpty()) return;
    if (m_playing) m_player.play(); else m_player.pause();
}

void WallforgeVideo::setFps(int fps) {
    fps = qBound(1, fps, 60);
    if (m_fps == fps) return;
    m_fps = fps;
    emit fpsChanged();
    m_frameTimer.setInterval(1000 / m_fps);
}

void WallforgeVideo::setMuted(bool muted) {
    if (m_muted == muted) return;
    m_muted = muted;
    emit mutedChanged();
    m_audio.setMuted(muted);
}

void WallforgeVideo::applySource() {
    if (m_source.isEmpty()) {
        m_player.stop();
        m_player.setSource(QUrl());
        return;
    }
    m_player.setSource(m_source);
    m_audio.setMuted(m_muted);
    if (m_playing) m_player.play(); else m_player.pause();
}

QSGNode *WallforgeVideo::updatePaintNode(QSGNode *oldNode, UpdatePaintNodeData *) {
    if (!m_frame.isValid()) { delete oldNode; return nullptr; }
    const QImage image = m_frame.toImage();
    if (image.isNull()) { delete oldNode; return nullptr; }

    auto *node = static_cast<QSGSimpleTextureNode *>(oldNode);
    if (!node) {
        node = new QSGSimpleTextureNode;
        node->setOwnsTexture(true);
    }

    QQuickWindow *win = window();
    if (!win) return node;

    QSGTexture *texture = win->createTextureFromImage(image);
    if (!texture) return node;

    const QSizeF frameSize(image.width(), image.height());
    const QSizeF itemSize(width(), height());
    if (frameSize.isEmpty() || itemSize.isEmpty()) { delete texture; return node; }

    const qreal scale = qMax(itemSize.width() / frameSize.width(),
                             itemSize.height() / frameSize.height());
    const QSizeF scaledSize = frameSize * scale;
    const QPointF offset((itemSize.width() - scaledSize.width()) / 2.0,
                         (itemSize.height() - scaledSize.height()) / 2.0);

    node->setTexture(texture);
    node->setRect(QRectF(offset, scaledSize));
    node->setFiltering(QSGTexture::Linear);
    return node;
}
