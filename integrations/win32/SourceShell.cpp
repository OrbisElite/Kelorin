/* © Orbis Elite, Inc. */
#include "SourcePane.h"
#include <shobjidl.h>
#include <thumbcache.h>
#include <propsys.h>
#include <new>
#include <cstdlib>
#include "../../preview/thumbnail.h"

static const CLSID KelorinHandler = {0x41852ac3, 0x70f7, 0x4c31, {0x97,0x0f,0x29,0x6e,0xe4,0x1a,0x82,0x60}};
static LONG objects = 0;
static HINSTANCE moduleHandle;

class SourceHandler final : public IInitializeWithStream, public IThumbnailProvider,
    public IPreviewHandler, public IOleWindow, public IObjectWithSite {
    LONG refs = 1;
    IStream *stream = nullptr;
    IUnknown *site = nullptr;
    HWND parent = nullptr;
    RECT rect = {};
    KnPane pane;
    HRESULT Read(std::vector<unsigned char> &data) {
        if (!stream) return E_UNEXPECTED;
        LARGE_INTEGER zero = {}; HRESULT hr = stream->Seek(zero, STREAM_SEEK_SET, nullptr);
        if (FAILED(hr)) return hr;
        data.resize(KN_PREVIEW_LIMIT + 1u); ULONG got = 0;
        hr = stream->Read(data.data(), static_cast<ULONG>(data.size()), &got);
        if (FAILED(hr)) return hr;
        if (got > KN_PREVIEW_LIMIT) return HRESULT_FROM_WIN32(ERROR_FILE_TOO_LARGE);
        data.resize(got); return S_OK;
    }
public:
    SourceHandler() { InterlockedIncrement(&objects); }
    ~SourceHandler() {
        pane.Close(); if (stream) stream->Release(); if (site) site->Release(); InterlockedDecrement(&objects);
    }
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID id, void **value) override {
        if (!value) return E_POINTER; *value = nullptr;
        if (id == IID_IUnknown || id == __uuidof(IInitializeWithStream)) *value = static_cast<IInitializeWithStream *>(this);
        else if (id == __uuidof(IThumbnailProvider)) *value = static_cast<IThumbnailProvider *>(this);
        else if (id == __uuidof(IPreviewHandler)) *value = static_cast<IPreviewHandler *>(this);
        else if (id == IID_IOleWindow) *value = static_cast<IOleWindow *>(this);
        else if (id == IID_IObjectWithSite) *value = static_cast<IObjectWithSite *>(this);
        else return E_NOINTERFACE;
        AddRef(); return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return static_cast<ULONG>(InterlockedIncrement(&refs)); }
    ULONG STDMETHODCALLTYPE Release() override {
        ULONG n = static_cast<ULONG>(InterlockedDecrement(&refs)); if (!n) delete this; return n;
    }
    HRESULT STDMETHODCALLTYPE Initialize(IStream *input, DWORD mode) override {
        (void)mode; if (!input) return E_POINTER; if (stream) return E_UNEXPECTED;
        stream = input; stream->AddRef(); return S_OK;
    }
    HRESULT STDMETHODCALLTYPE GetThumbnail(UINT size, HBITMAP *bitmap, WTS_ALPHATYPE *alpha) override {
        if (!bitmap || !alpha) return E_POINTER; *bitmap = nullptr; *alpha = WTSAT_UNKNOWN;
        if (size < 16 || size > 1024) return E_INVALIDARG;
        try {
            std::vector<unsigned char> data; HRESULT hr = Read(data); if (FAILED(hr)) return hr;
            unsigned char empty = 0;
            unsigned char *rgba = kn_thumbnail(data.empty() ? &empty : data.data(), data.size(), size);
            if (!rgba) return E_OUTOFMEMORY;
            BITMAPINFO info = {}; info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
            info.bmiHeader.biWidth = static_cast<LONG>(size); info.bmiHeader.biHeight = -static_cast<LONG>(size);
            info.bmiHeader.biPlanes = 1; info.bmiHeader.biBitCount = 32; info.bmiHeader.biCompression = BI_RGB;
            void *pixels = nullptr; HBITMAP result = CreateDIBSection(nullptr, &info, DIB_RGB_COLORS, &pixels, nullptr, 0);
            if (!result) { free(rgba); return E_OUTOFMEMORY; }
            auto *bgra = static_cast<unsigned char *>(pixels);
            for (size_t i = 0; i < static_cast<size_t>(size) * size; ++i) {
                unsigned a = rgba[i * 4 + 3];
                bgra[i * 4] = static_cast<unsigned char>(rgba[i * 4 + 2] * a / 255);
                bgra[i * 4 + 1] = static_cast<unsigned char>(rgba[i * 4 + 1] * a / 255);
                bgra[i * 4 + 2] = static_cast<unsigned char>(rgba[i * 4] * a / 255);
                bgra[i * 4 + 3] = static_cast<unsigned char>(a);
            }
            free(rgba); *bitmap = result; *alpha = WTSAT_ARGB; return S_OK;
        } catch (...) { return E_OUTOFMEMORY; }
    }
    HRESULT STDMETHODCALLTYPE SetWindow(HWND window, const RECT *bounds) override {
        if (!bounds) return E_POINTER; parent = window; rect = *bounds;
        if (pane.root) { SetParent(pane.root, window); pane.Resize(rect); } return S_OK;
    }
    HRESULT STDMETHODCALLTYPE SetRect(const RECT *bounds) override {
        if (!bounds) return E_POINTER; rect = *bounds; pane.Resize(rect); return S_OK;
    }
    HRESULT STDMETHODCALLTYPE DoPreview() override {
        if (!parent) return E_UNEXPECTED;
        try {
            std::vector<unsigned char> data; HRESULT hr = Read(data); if (FAILED(hr)) return hr;
            return pane.Create(parent, rect, data.data(), data.size(), moduleHandle) ? S_OK : E_FAIL;
        } catch (...) { return E_OUTOFMEMORY; }
    }
    HRESULT STDMETHODCALLTYPE Unload() override {
        pane.Close(); if (stream) { stream->Release(); stream = nullptr; } return S_OK;
    }
    HRESULT STDMETHODCALLTYPE SetFocus() override { if (pane.text) ::SetFocus(pane.text); return S_OK; }
    HRESULT STDMETHODCALLTYPE QueryFocus(HWND *window) override { if (!window) return E_POINTER; *window = ::GetFocus(); return S_OK; }
    HRESULT STDMETHODCALLTYPE TranslateAccelerator(MSG *message) override {
        if (!message) return E_POINTER;
        IPreviewHandlerFrame *frame = nullptr;
        if (site && SUCCEEDED(site->QueryInterface(IID_PPV_ARGS(&frame)))) {
            HRESULT hr = frame->TranslateAccelerator(message); frame->Release(); return hr;
        }
        return S_FALSE;
    }
    HRESULT STDMETHODCALLTYPE GetWindow(HWND *window) override { if (!window) return E_POINTER; *window = pane.root; return S_OK; }
    HRESULT STDMETHODCALLTYPE ContextSensitiveHelp(BOOL) override { return E_NOTIMPL; }
    HRESULT STDMETHODCALLTYPE SetSite(IUnknown *value) override {
        if (value) value->AddRef(); if (site) site->Release(); site = value; return S_OK;
    }
    HRESULT STDMETHODCALLTYPE GetSite(REFIID id, void **value) override {
        if (!value) return E_POINTER; *value = nullptr; return site ? site->QueryInterface(id, value) : E_FAIL;
    }
};

class Factory final : public IClassFactory {
    LONG refs = 1;
public:
    Factory() { InterlockedIncrement(&objects); }
    ~Factory() { InterlockedDecrement(&objects); }
    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID id, void **value) override {
        if (!value) return E_POINTER; *value = nullptr;
        if (id != IID_IUnknown && id != IID_IClassFactory) return E_NOINTERFACE;
        *value = static_cast<IClassFactory *>(this); AddRef(); return S_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return static_cast<ULONG>(InterlockedIncrement(&refs)); }
    ULONG STDMETHODCALLTYPE Release() override { ULONG n = static_cast<ULONG>(InterlockedDecrement(&refs)); if (!n) delete this; return n; }
    HRESULT STDMETHODCALLTYPE CreateInstance(IUnknown *outer, REFIID id, void **value) override {
        if (!value) return E_POINTER; *value = nullptr; if (outer) return CLASS_E_NOAGGREGATION;
        SourceHandler *handler = new(std::nothrow) SourceHandler; if (!handler) return E_OUTOFMEMORY;
        HRESULT hr = handler->QueryInterface(id, value); handler->Release(); return hr;
    }
    HRESULT STDMETHODCALLTYPE LockServer(BOOL lock) override {
        if (lock) InterlockedIncrement(&objects); else InterlockedDecrement(&objects); return S_OK;
    }
};

extern "C" BOOL WINAPI DllMain(HINSTANCE module, DWORD reason, void *) {
    if (reason == DLL_PROCESS_ATTACH) { moduleHandle = module; DisableThreadLibraryCalls(module); } return TRUE;
}
extern "C" HRESULT __stdcall DllCanUnloadNow() { return InterlockedCompareExchange(&objects, 0, 0) == 0 ? S_OK : S_FALSE; }
extern "C" HRESULT __stdcall DllGetClassObject(REFCLSID clsid, REFIID iid, void **value) {
    if (!value) return E_POINTER; *value = nullptr;
    if (clsid != KelorinHandler) return CLASS_E_CLASSNOTAVAILABLE;
    Factory *factory = new(std::nothrow) Factory; if (!factory) return E_OUTOFMEMORY;
    HRESULT hr = factory->QueryInterface(iid, value); factory->Release(); return hr;
}
