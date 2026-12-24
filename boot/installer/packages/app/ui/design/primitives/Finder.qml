import QtQuick
import QtQml.Models

Pane {
    id: root

    property var source
    property var roles: []
    property string sortRole
    property string hiddenKey
    property string query
    property var entries: []
    readonly property var shown: {
        const needle = query.toLowerCase();
        if (needle.length === 0)
            return entries;
        return entries.map(entry => ({
                    entry: entry,
                    score: Math.min(...roles.map(role => fuzzy(entry[role].toLowerCase(), needle)))
                })).filter(match => match.score < Infinity).sort((a, b) => a.score - b.score || a.entry.order - b.entry.order).map(match => match.entry);
    }

    function fuzzy(text: string, needle: string): real {
        let at = -1;
        let first = -1;
        let gaps = 0;
        for (const letter of needle) {
            const next = text.indexOf(letter, at + 1);
            if (next < 0)
                return Infinity;
            if (first < 0)
                first = next;
            else
                gaps += next - at - 1;
            at = next;
        }
        return first + 2 * gaps;
    }

    function collect() {
        const all = [];
        for (let row = 0; row < rows.count; ++row) {
            const data = rows.items.get(row).model;
            if (hiddenKey.length > 0 && data.key === hiddenKey)
                continue;
            const entry = {
                row: row
            };
            for (const role of roles)
                entry[role] = String(data[role]);
            all.push(entry);
        }
        if (sortRole.length > 0)
            all.sort((a, b) => a[sortRole].localeCompare(b[sortRole]));
        all.forEach((entry, order) => entry.order = order);
        entries = all;
    }

    function filter(text: string) {
        query = text;
        list.currentIndex = text.length > 0 ? 0 : -1;
        list.positionViewAtBeginning();
    }

    typing: true
    matching: query.length > 0
    model: shown
    Component.onCompleted: collect()
    onTyped: text => filter(query + text)
    onErased: filter(query.slice(0, -1))
    onCleared: filter("")

    DelegateModel {
        id: rows
        model: root.source
        delegate: Item {}
    }

    Connections {
        target: rows.items
        function onChanged() {
            root.collect();
        }
    }
}
