/*
 * hid.dll proxy for worldsmith.
 *
 * Darner v2026.12.05+ removed the loader that read %LOCALAPPDATA%\darner\mods, so worldsmith.dll
 * is no longer loaded by the launcher. darner.exe imports hid.dll; the copy of hid.dll beside
 * darner.exe is loaded at process start (hid.dll is not a KnownDLL), and its DllMain starts
 * worldsmith.dll from the same folder. All 47 hid.dll exports are forwarded to hid_orig.dll so
 * HID / controller code keeps working.
 *
 * Deploy hid.dll, hid_orig.dll (the real C:\Windows\System32\hid.dll) and worldsmith.dll beside
 * darner.exe. Delete the three to uninstall.
 */
#include <windows.h>

static HMODULE g_orig;
typedef void* (*Fn8)(void*, void*, void*, void*, void*, void*, void*, void*);

#define HID_FUNCS(X) \
    X(HidD_FlushQueue) X(HidD_FreePreparsedData) X(HidD_GetAttributes) X(HidD_GetConfiguration) \
    X(HidD_GetFeature) X(HidD_GetHidGuid) X(HidD_GetIndexedString) X(HidD_GetInputReport) \
    X(HidD_GetManufacturerString) X(HidD_GetMsGenreDescriptor) X(HidD_GetNumInputBuffers) \
    X(HidD_GetPhysicalDescriptor) X(HidD_GetPreparsedData) X(HidD_GetProductString) \
    X(HidD_GetSerialNumberString) X(HidD_Hello) X(HidD_SetConfiguration) X(HidD_SetFeature) \
    X(HidD_SetNumInputBuffers) X(HidD_SetOutputReport) X(HidP_GetButtonArray) X(HidP_GetButtonCaps) \
    X(HidP_GetCaps) X(HidP_GetData) X(HidP_GetExtendedAttributes) X(HidP_GetLinkCollectionNodes) \
    X(HidP_GetScaledUsageValue) X(HidP_GetSpecificButtonCaps) X(HidP_GetSpecificValueCaps) \
    X(HidP_GetUsageValue) X(HidP_GetUsageValueArray) X(HidP_GetUsages) X(HidP_GetUsagesEx) \
    X(HidP_GetValueCaps) X(HidP_GetVersionInternal) X(HidP_InitializeReportForID) \
    X(HidP_MaxDataListLength) X(HidP_MaxUsageListLength) X(HidP_SetButtonArray) X(HidP_SetData) \
    X(HidP_SetScaledUsageValue) X(HidP_SetUsageValue) X(HidP_SetUsageValueArray) X(HidP_SetUsages) \
    X(HidP_TranslateUsagesToI8042ScanCodes) X(HidP_UnsetUsages) X(HidP_UsageListDifference)

#define DECL(n) static void* p_##n;
HID_FUNCS(DECL)

/* x64 uses one calling convention for these, so a generic 8-argument tail-call forwards any of
 * them exactly (the callee ignores extra registers/stack). */
/* The exports are named and mapped in hid.def, so no __declspec(dllexport) here: the table
 * then matches the real hid.dll (47 names) with no ws_ aliases. */
#define IMPL(n) void* ws_##n(void* a, void* b, void* c, void* d, void* e, void* f, void* g, void* h) { \
    if (!p_##n) return 0; \
    return ((Fn8)p_##n)(a, b, c, d, e, f, g, h); \
}
HID_FUNCS(IMPL)

static void plog(const wchar_t* stage, DWORD err) {
    wchar_t dir[MAX_PATH];
    DWORD n = GetEnvironmentVariableW(L"LOCALAPPDATA", dir, MAX_PATH);
    if (n == 0 || n >= MAX_PATH) return;
    lstrcatW(dir, L"\\worldsmith");
    CreateDirectoryW(dir, NULL);
    lstrcatW(dir, L"\\proxy.log");
    HANDLE f = CreateFileW(dir, FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE, NULL, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) return;
    char buf[600];
    int len = wsprintfA(buf, "%ls err=%lu\r\n", stage, err);
    DWORD w = 0;
    WriteFile(f, buf, (DWORD)len, &w, NULL);
    CloseHandle(f);
}

static DWORD WINAPI ws_thread(LPVOID param) {
    wchar_t path[MAX_PATH];
    if (!GetModuleFileNameW((HMODULE)param, path, MAX_PATH)) { plog(L"self path failed", GetLastError()); return 0; }
    wchar_t* s = wcsrchr(path, L'\\');
    if (!s) return 0;
    *(s + 1) = L'\0';
    lstrcatW(path, L"worldsmith.dll");
    /* Darner narrows the DLL search path, so ask for the DLL's own folder explicitly; that is
     * where VCRUNTIME140.dll (next to darner.exe) is found. Fall back to a plain LoadLibrary. */
    HMODULE m = LoadLibraryExW(path, NULL, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS);
    if (!m) {
        DWORD e = GetLastError();
        plog(path, e);
        m = LoadLibraryW(path);
        if (!m) plog(L"plain LoadLibrary failed", GetLastError());
    }
    return 0;
}

BOOL APIENTRY DllMain(HMODULE h, DWORD reason, LPVOID r) {
    (void)r;
    if (reason == DLL_PROCESS_ATTACH) {
        DisableThreadLibraryCalls(h);
        wchar_t path[MAX_PATH];
        if (GetModuleFileNameW(h, path, MAX_PATH)) {
            wchar_t* s = wcsrchr(path, L'\\');
            if (s) {
                *(s + 1) = L'\0';
                wchar_t orig[MAX_PATH];
                lstrcpyW(orig, path);
                lstrcatW(orig, L"hid_orig.dll");
                g_orig = LoadLibraryW(orig);
            }
        }
        if (!g_orig) g_orig = LoadLibraryW(L"C:\\Windows\\System32\\hid.dll");
        if (g_orig) {
#define BIND(n) p_##n = (void*)GetProcAddress(g_orig, #n);
            HID_FUNCS(BIND)
#undef BIND
        } else {
            plog(L"hid_orig load failed", GetLastError());
        }
        /* Loading worldsmith from DllMain would hold the loader lock while it starts its own
         * threads and file IO; do it on a worker thread instead. */
        HANDLE t = CreateThread(NULL, 0, ws_thread, (LPVOID)h, 0, NULL);
        if (t) CloseHandle(t);
    }
    return TRUE;
}
