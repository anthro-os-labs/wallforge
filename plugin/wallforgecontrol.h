#pragma once

#include <QObject>
#include <QFileSystemWatcher>
#include <QProcess>

class WallforgeControl : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool paused READ paused NOTIFY pausedChanged)
    Q_PROPERTY(QString activeVideo READ activeVideo NOTIFY activeVideoChanged)

public:
    static WallforgeControl *instance();
    bool paused() const;
    QString activeVideo() const;

    Q_INVOKABLE void refresh();
    Q_INVOKABLE void restoreFallbackWallpaper();

public slots:
    Q_SCRIPTABLE void setFullscreen(bool fullscreen);

signals:
    void pausedChanged();
    void activeVideoChanged();
    void playbackError(const QString &message);

private:
    explicit WallforgeControl(QObject *parent = nullptr);
    void loadState();
    void writeStatus(const QString &state, const QString &detail = {});

    QFileSystemWatcher m_watcher;
    QProcess m_restoreProcess;
    bool m_paused = false;
    QString m_activeVideo;
};
