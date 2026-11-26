#include <QQmlEngine>
#include <QtQml/QtQml>
#include "wallforgecontrol.h"
#include "wallforgevideo.h"

static void registerTypes() {
    qmlRegisterType<WallforgeVideo>("org.kde.wallforge", 1, 0, "WallforgeVideo");
    qmlRegisterSingletonInstance("org.kde.wallforge", 1, 0, "WallforgeControl", WallforgeControl::instance());
    qmlRegisterSingletonInstance("org.kde.wallforge", 1, 0, "FullscreenMonitor", WallforgeControl::instance());
}

Q_COREAPP_STARTUP_FUNCTION(registerTypes)
