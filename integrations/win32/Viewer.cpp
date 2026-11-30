/* © Orbis Elite, Inc. */
#include "SourcePane.h"
#include <shellapi.h>

static LRESULT CALLBACK WindowProc(HWND window, UINT message, WPARAM wparam, LPARAM lparam) {
    auto *pane = reinterpret_cast<KnPane *>(GetWindowLongPtrW(window, GWLP_USERDATA));
    if (message == WM_SIZE && pane) { RECT rect; GetClientRect(window, &rect); pane->Resize(rect); return 0; }
    if (message == WM_DESTROY) { PostQuitMessage(0); return 0; }
    return DefWindowProcW(window, message, wparam, lparam);
}

int WINAPI wWinMain(HINSTANCE module, HINSTANCE, PWSTR, int show) {
    int argc = 0; wchar_t **args = CommandLineToArgvW(GetCommandLineW(), &argc);
    if (!args || argc != 2) { if (args) LocalFree(args); MessageBoxW(nullptr, L"Open a .kn source file with Kelorin.", L"KELORIN", MB_OK); return 2; }
    HANDLE file = CreateFileW(args[1], GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, nullptr);
    LocalFree(args);
    if (file == INVALID_HANDLE_VALUE) return 1;
    std::vector<unsigned char> data(65537); DWORD count = 0;
    BOOL ok = ReadFile(file, data.data(), static_cast<DWORD>(data.size()), &count, nullptr); CloseHandle(file);
    if (!ok || count > 65536) { MessageBoxW(nullptr, L"Preview requires a readable source file of at most 64 KiB.", L"KELORIN", MB_OK | MB_ICONWARNING); return 1; }
    data.resize(count);
    WNDCLASSW wc = {}; wc.hInstance = module; wc.lpfnWndProc = WindowProc;
    wc.lpszClassName = L"KelorinSourceViewer"; wc.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    wc.hbrBackground = reinterpret_cast<HBRUSH>(COLOR_WINDOW + 1);
    wc.hIcon = static_cast<HICON>(LoadImageW(nullptr,
        KnResource(module, L"KelorinDeveloper.ico").c_str(), IMAGE_ICON,
        GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON), LR_LOADFROMFILE));
    if (!RegisterClassW(&wc)) return 1;
    HWND window = CreateWindowExW(0, wc.lpszClassName, L"KELORIN — Source Preview", WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 920, 720, nullptr, nullptr, module, nullptr);
    if (!window) return 1;
    KnPane pane; RECT rect; GetClientRect(window, &rect);
    if (!pane.Create(window, rect, data.data(), data.size(), module)) { DestroyWindow(window); return 1; }
    SetWindowLongPtrW(window, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(&pane)); ShowWindow(window, show);
    MSG message = {}; while (GetMessageW(&message, nullptr, 0, 0) > 0) { TranslateMessage(&message); DispatchMessageW(&message); }
    UnregisterClassW(wc.lpszClassName, module);
    if (wc.hIcon) DestroyIcon(wc.hIcon);
    return 0;
}
