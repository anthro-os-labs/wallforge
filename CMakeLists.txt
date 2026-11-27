cmake_minimum_required(VERSION 3.23)
project(wallforge VERSION 1.0.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(ECM REQUIRED NO_MODULE)
set(CMAKE_MODULE_PATH ${ECM_MODULE_PATH} ${CMAKE_SOURCE_DIR}/cmake)
include(KDEInstallDirs)
include(KDECMakeSettings)

set(CMAKE_SKIP_INSTALL_RPATH ON)
set(WALLFORGE_QML_DIR "${KDE_INSTALL_LIBDIR}/qt6/qml")

find_package(Qt6 REQUIRED COMPONENTS Core Gui Qml Quick Multimedia DBus)

add_library(wallforgeplugin SHARED
    plugin/plugin.cpp
    plugin/wallforgecontrol.cpp
    plugin/wallforgevideo.cpp
)

target_compile_definitions(wallforgeplugin PRIVATE
    WALLFORF_KWIN_SCRIPT="${KDE_INSTALL_FULL_DATADIR}/wallforge/kwin/wallforge-fullscreen.js")

target_link_libraries(wallforgeplugin PRIVATE
    Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::Multimedia Qt6::DBus)

install(TARGETS wallforgeplugin LIBRARY DESTINATION ${WALLFORGE_QML_DIR}/org/kde/wallforge)
install(FILES plugin/qmldir DESTINATION ${WALLFORGE_QML_DIR}/org/kde/wallforge)
install(DIRECTORY plasma/ DESTINATION ${KDE_INSTALL_DATADIR}/plasma/wallpapers/org.kde.wallforge)
install(FILES kwin/wallforge-fullscreen.js DESTINATION ${KDE_INSTALL_DATADIR}/wallforge/kwin)
