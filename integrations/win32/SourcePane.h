/* © Orbis Elite, Inc. */
#pragma once
#define NOMINMAX
#include <windows.h>
#include <string>
#include <vector>
#include <climits>

inline std::wstring KnResource(HINSTANCE module, const wchar_t *name) {
    wchar_t path[32768] = {};
    DWORD length = GetModuleFileNameW(module, path, 32768);
    if (!length || length == 32768) return L"";
    std::wstring value(path); size_t slash = value.find_last_of(L"\\/");
    return value.substr(0, slash + 1) + name;
}

struct KnPane {
    HWND root = nullptr, header = nullptr, label = nullptr, text = nullptr, iconView = nullptr;
    HFONT titleFont = nullptr;
    HICON icon = nullptr;
    ~KnPane() { Close(); }
    void Close() {
        if (root) DestroyWindow(root);
        root = header = label = text = iconView = nullptr;
        if (titleFont) DeleteObject(titleFont);
        if (icon) DestroyIcon(icon);
        titleFont = nullptr; icon = nullptr;
    }
    bool Create(HWND parent, const RECT &rect, const unsigned char *data, size_t size, HINSTANCE module) {
        Close();
        if (size > 65536 || size > INT_MAX) return false;
        int count = size ? MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, reinterpret_cast<const char *>(data), static_cast<int>(size), nullptr, 0) : 0;
        if (size && !count) return false;
        std::wstring source(static_cast<size_t>(count), L'\0');
        if (count) MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, reinterpret_cast<const char *>(data), static_cast<int>(size), &source[0], count);
        std::wstring displayed;
        for (size_t i = 0; i < source.size(); ++i) {
            if (source[i] == L'\n' && (!i || source[i - 1] != L'\r')) displayed += L'\r';
            displayed += source[i] ? source[i] : L'\uFFFD';
        }
        root = CreateWindowExW(0, L"STATIC", L"", WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN, 0, 0, 1, 1, parent, nullptr, module, nullptr);
        if (!root) return false;
        header = CreateWindowExW(0, L"STATIC", L"KELORIN", WS_CHILD | WS_VISIBLE, 20, 16, 240, 36, root, nullptr, module, nullptr);
        label = CreateWindowExW(0, L"STATIC", L".kn source file — read-only preview", WS_CHILD | WS_VISIBLE, 20, 54, 380, 24, root, nullptr, module, nullptr);
        NONCLIENTMETRICSW metrics = {}; metrics.cbSize = sizeof metrics;
        SystemParametersInfoW(SPI_GETNONCLIENTMETRICS, sizeof metrics, &metrics, 0);
        LOGFONTW font = metrics.lfMessageFont; font.lfHeight = -26; font.lfWeight = FW_BOLD;
        titleFont = CreateFontIndirectW(&font);
        SendMessageW(header, WM_SETFONT, reinterpret_cast<WPARAM>(titleFont), TRUE);
        SendMessageW(label, WM_SETFONT, reinterpret_cast<WPARAM>(GetStockObject(DEFAULT_GUI_FONT)), TRUE);
        icon = static_cast<HICON>(LoadImageW(nullptr, KnResource(module, L"KelorinSource.ico").c_str(), IMAGE_ICON, 48, 48, LR_LOADFROMFILE));
        iconView = CreateWindowExW(0, L"STATIC", L"", WS_CHILD | WS_VISIBLE | SS_ICON, 0, 16, 48, 48, root, nullptr, module, nullptr);
        SendMessageW(iconView, STM_SETICON, reinterpret_cast<WPARAM>(icon), 0);
        text = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", displayed.c_str(), WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_HSCROLL | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | ES_AUTOHSCROLL, 20, 90, 1, 1, root, nullptr, module, nullptr);
        SendMessageW(text, WM_SETFONT, reinterpret_cast<WPARAM>(GetStockObject(ANSI_FIXED_FONT)), TRUE);
        Resize(rect); return header && label && text;
    }
    void Resize(const RECT &rect) {
        int width = rect.right - rect.left, height = rect.bottom - rect.top;
        if (!root) return;
        MoveWindow(root, rect.left, rect.top, width > 0 ? width : 1, height > 0 ? height : 1, TRUE);
        MoveWindow(text, 20, 90, width > 40 ? width - 40 : 1, height > 110 ? height - 110 : 1, TRUE);
        MoveWindow(iconView, width > 80 ? width - 68 : 0, 16, 48, 48, TRUE);
    }
};
