#include "wallforgecontrol.h"
#include <QDBusConnection>
#include <QDBusInterface>
#include <QDBusReply>
#include <QDir>
#include <QFile>
#include <QJsonDocument>
#include <QJsonObject>
#include <QStandardPaths>

WallforgeControl *WallforgeControl::instance() {
    static WallforgeControl control;
    return &control;
}

WallforgeControl::WallforgeControl(QObject *parent) : QObject(parent) {
    const QString runtimeDir = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation)
        + QStringLiteral("/wallforge");
    QDir().mkpath(runtimeDir);

    const QString statePath = runtimeDir + QStringLiteral("/state.json");
    m_watcher.addPath(statePath);
    connect(&m_watcher, &QFileSystemWatcher::fileChanged, this, [this, statePath] {
        if (!m_watcher.files().contains(statePath)) m_watcher.addPath(statePath);
        loadState();
    });

    connect(&m_restoreProcess, &QProcess::errorOccurred, this, [this](QProcess::ProcessError) {
        writeStatus(QStringLiteral("error"), QStringLiteral("cannot restore static wallpaper"));
    });

    loadState();

    QDBusConnection::sessionBus().registerService(QStringLiteral("org.kde.Wallforge"));
    QDBusConnection::sessionBus().registerObject(QStringLiteral("/wallforge"), this,
        QDBusConnection::ExportScriptableSlots | QDBusConnection::ExportAllProperties);

    QDBusInterface scripting(QStringLiteral("org.kde.KWin"), QStringLiteral("/Scripting"),
                             QStringLiteral("org.kde.kwin.Scripting"));
    if (scripting.isValid()) {
        QDBusReply<int> id = scripting.call(QStringLiteral("loadScript"),
                                            QStringLiteral(WALLFORF_KWIN_SCRIPT));
        if (id.isValid()) {
            QDBusInterface script(QStringLiteral("org.kde.KWin"),
                                  QStringLiteral("/Scripting/Script%1").arg(id.value()),
                                  QStringLiteral("org.kde.kwin.Script"));
            script.call(QStringLiteral("run"));
        }
    }
}

bool WallforgeControl::paused() const { return m_paused; }
QString WallforgeControl::activeVideo() const { return m_activeVideo; }
void WallforgeControl::refresh() { loadState(); }

void WallforgeControl::loadState() {
    const QString statePath = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation)
        + QStringLiteral("/wallforge/state.json");
    QFile file(statePath);
    if (!file.open(QIODevice::ReadOnly)) {
        writeStatus(QStringLiteral("idle"), QStringLiteral("state file unavailable"));
        return;
    }

    QJsonParseError parseError;
    const QJsonDocument document = QJsonDocument::fromJson(file.readAll(), &parseError);
    if (parseError.error != QJsonParseError::NoError || !document.isObject()) {
        writeStatus(QStringLiteral("error"), QStringLiteral("invalid state JSON"));
        restoreFallbackWallpaper();
        return;
    }

    const QJsonObject object = document.object();
    const bool paused = object.value(QStringLiteral("paused")).toBool(false);
    const QString video = object.value(QStringLiteral("monitors")).toObject()
        .value(QStringLiteral("default")).toObject()
        .value(QStringLiteral("video")).toString();

    if (video.isEmpty() || !QFile::exists(video)) {
        writeStatus(QStringLiteral("error"), QStringLiteral("video file missing"));
        restoreFallbackWallpaper();
        return;
    }

    if (paused != m_paused) { m_paused = paused; emit pausedChanged(); }
    if (video != m_activeVideo) { m_activeVideo = video; emit activeVideoChanged(); }
    writeStatus(paused ? QStringLiteral("paused") : QStringLiteral("playing"), video);
}

void WallforgeControl::restoreFallbackWallpaper() {
    const QString configPath = QStandardPaths::writableLocation(QStandardPaths::ConfigLocation)
        + QStringLiteral("/wallforge/config.toml");
    QFile config(configPath);
    if (!config.open(QIODevice::ReadOnly | QIODevice::Text)) return;

    QString fallback;
    const QStringList lines = QString::fromUtf8(config.readAll()).split(QLatin1Char('\n'));
    for (const QString &line : lines) {
        const QString trimmed = line.trimmed();
        if (trimmed.startsWith(QStringLiteral("fallback_wallpaper"))) {
            const int start = trimmed.indexOf(QLatin1Char('"'));
            const int end = trimmed.lastIndexOf(QLatin1Char('"'));
            if (start >= 0 && end > start) fallback = trimmed.mid(start + 1, end - start - 1);
        }
    }

    if (fallback.isEmpty() || !QFile::exists(fallback)) {
        writeStatus(QStringLiteral("error"), QStringLiteral("no valid fallback wallpaper"));
        return;
    }

    m_restoreProcess.startDetached(QStringLiteral("plasma-apply-wallpaperimage"), {fallback});
    writeStatus(QStringLiteral("fallback"), fallback);
}

void WallforgeControl::writeStatus(const QString &state, const QString &detail) {
    const QString statusPath = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation)
        + QStringLiteral("/wallforge/status.json");
    QJsonObject object;
    object.insert(QStringLiteral("state"), state);
    object.insert(QStringLiteral("detail"), detail);
    QFile file(statusPath);
    if (file.open(QIODevice::WriteOnly | QIODevice::Truncate)) {
        file.write(QJsonDocument(object).toJson(QJsonDocument::Compact));
    }
}

void WallforgeControl::setFullscreen(bool fullscreen) {
    Q_UNUSED(fullscreen);
    emit pausedChanged();
}
