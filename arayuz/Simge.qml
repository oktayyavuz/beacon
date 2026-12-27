import QtQuick
import org.kde.kirigami as Kirigami

Kirigami.Icon { property string ad; width: 26; height: 26; source: ad || "application-x-executable"; fallback: "application-x-executable" }
