#pragma once
#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>
#include <QtCore/QString>
/// Pencereyi öne getirir. Wayland'de bunun için çağıranın verdiği jeton gerekir.
inline void ek_one(const QString &jeton) {
    if (!jeton.isEmpty()) qputenv("XDG_ACTIVATION_TOKEN", jeton.toUtf8());
    for (QWindow *w : QGuiApplication::topLevelWindows()) if (w->isVisible()) { if (w->windowStates() & Qt::WindowMinimized) w->setWindowStates(w->windowStates() & ~Qt::WindowMinimized); w->raise(); w->requestActivate(); }
}
