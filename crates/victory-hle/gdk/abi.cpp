// Local adapter compiled against the installed public Windows GDK headers.
// This file contains no SDK implementation or copied SDK declarations.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <cstddef>
#include <cstdint>
#include <ctime>
#include <grdk.h>
#include <XGameRuntimeTypes.h>
#include <XAsyncProvider.h>
#include <XUser.h>
#include <XGameSave.h>
#include <XPackage.h>
#include <XSystem.h>
#include <GameInput.h>

static constexpr size_t facts[] = {
    sizeof(GUID), // 0: GUID.size
    alignof(GUID), // 1: GUID.align
    offsetof(GUID, Data1), // 2: GUID.Data1
    offsetof(GUID, Data2), // 3: GUID.Data2
    offsetof(GUID, Data3), // 4: GUID.Data3
    offsetof(GUID, Data4), // 5: GUID.Data4
    sizeof(XAsyncBlock), // 6: XAsyncBlock.size
    alignof(XAsyncBlock), // 7: XAsyncBlock.align
    offsetof(XAsyncBlock, queue), // 8: XAsyncBlock.queue
    offsetof(XAsyncBlock, context), // 9: XAsyncBlock.context
    offsetof(XAsyncBlock, callback), // 10: XAsyncBlock.callback
    offsetof(XAsyncBlock, internal), // 11: XAsyncBlock.internal
    sizeof(XAsyncProviderData), // 12: XAsyncProviderData.size
    alignof(XAsyncProviderData), // 13: XAsyncProviderData.align
    offsetof(XAsyncProviderData, async), // 14: XAsyncProviderData.async
    offsetof(XAsyncProviderData, bufferSize), // 15: XAsyncProviderData.bufferSize
    offsetof(XAsyncProviderData, buffer), // 16: XAsyncProviderData.buffer
    offsetof(XAsyncProviderData, context), // 17: XAsyncProviderData.context
    sizeof(XVersion), // 18: XVersion.size
    alignof(XVersion), // 19: XVersion.align
    offsetof(XVersion, major), // 20: XVersion.major
    offsetof(XVersion, minor), // 21: XVersion.minor
    offsetof(XVersion, build), // 22: XVersion.build
    offsetof(XVersion, revision), // 23: XVersion.revision
    sizeof(XSystemAnalyticsInfo), // 24: XSystemAnalyticsInfo.size
    alignof(XSystemAnalyticsInfo), // 25: XSystemAnalyticsInfo.align
    offsetof(XSystemAnalyticsInfo, osVersion), // 26: XSystemAnalyticsInfo.osVersion
    offsetof(XSystemAnalyticsInfo, hostingOsVersion), // 27: XSystemAnalyticsInfo.hostingOsVersion
    offsetof(XSystemAnalyticsInfo, family), // 28: XSystemAnalyticsInfo.family
    offsetof(XSystemAnalyticsInfo, form), // 29: XSystemAnalyticsInfo.form
    sizeof(XPackageInstallationProgress), // 30: XPackageInstallationProgress.size
    alignof(XPackageInstallationProgress), // 31: XPackageInstallationProgress.align
    offsetof(XPackageInstallationProgress, totalBytes), // 32: XPackageInstallationProgress.totalBytes
    offsetof(XPackageInstallationProgress, installedBytes), // 33: XPackageInstallationProgress.installedBytes
    offsetof(XPackageInstallationProgress, launchBytes), // 34: XPackageInstallationProgress.launchBytes
    offsetof(XPackageInstallationProgress, launchable), // 35: XPackageInstallationProgress.launchable
    offsetof(XPackageInstallationProgress, completed), // 36: XPackageInstallationProgress.completed
    sizeof(XGameSaveContainerInfo), // 37: XGameSaveContainerInfo.size
    alignof(XGameSaveContainerInfo), // 38: XGameSaveContainerInfo.align
    offsetof(XGameSaveContainerInfo, name), // 39: XGameSaveContainerInfo.name
    offsetof(XGameSaveContainerInfo, displayName), // 40: XGameSaveContainerInfo.displayName
    offsetof(XGameSaveContainerInfo, blobCount), // 41: XGameSaveContainerInfo.blobCount
    offsetof(XGameSaveContainerInfo, totalSize), // 42: XGameSaveContainerInfo.totalSize
    offsetof(XGameSaveContainerInfo, lastModifiedTime), // 43: XGameSaveContainerInfo.lastModifiedTime
    offsetof(XGameSaveContainerInfo, needsSync), // 44: XGameSaveContainerInfo.needsSync
    sizeof(XGameSaveBlobInfo), // 45: XGameSaveBlobInfo.size
    alignof(XGameSaveBlobInfo), // 46: XGameSaveBlobInfo.align
    offsetof(XGameSaveBlobInfo, name), // 47: XGameSaveBlobInfo.name
    offsetof(XGameSaveBlobInfo, size), // 48: XGameSaveBlobInfo.size
    sizeof(GameInputGamepadState), // 49: GameInputGamepadState.size
    alignof(GameInputGamepadState), // 50: GameInputGamepadState.align
    offsetof(GameInputGamepadState, buttons), // 51: GameInputGamepadState.buttons
    offsetof(GameInputGamepadState, leftTrigger), // 52: GameInputGamepadState.leftTrigger
    offsetof(GameInputGamepadState, rightTrigger), // 53: GameInputGamepadState.rightTrigger
    offsetof(GameInputGamepadState, leftThumbstickX), // 54: GameInputGamepadState.leftThumbstickX
    offsetof(GameInputGamepadState, leftThumbstickY), // 55: GameInputGamepadState.leftThumbstickY
    offsetof(GameInputGamepadState, rightThumbstickX), // 56: GameInputGamepadState.rightThumbstickX
    offsetof(GameInputGamepadState, rightThumbstickY), // 57: GameInputGamepadState.rightThumbstickY
    sizeof(GameInputKeyState), // 58: GameInputKeyState.size
    alignof(GameInputKeyState), // 59: GameInputKeyState.align
    offsetof(GameInputKeyState, scanCode), // 60: GameInputKeyState.scanCode
    offsetof(GameInputKeyState, codePoint), // 61: GameInputKeyState.codePoint
    offsetof(GameInputKeyState, virtualKey), // 62: GameInputKeyState.virtualKey
    offsetof(GameInputKeyState, isDeadKey), // 63: GameInputKeyState.isDeadKey
    sizeof(GameInputMouseState), // 64: GameInputMouseState.size
    alignof(GameInputMouseState), // 65: GameInputMouseState.align
    offsetof(GameInputMouseState, buttons), // 66: GameInputMouseState.buttons
    offsetof(GameInputMouseState, positionX), // 67: GameInputMouseState.positionX
    offsetof(GameInputMouseState, positionY), // 68: GameInputMouseState.positionY
    offsetof(GameInputMouseState, wheelX), // 69: GameInputMouseState.wheelX
    offsetof(GameInputMouseState, wheelY), // 70: GameInputMouseState.wheelY
    static_cast<size_t>(XAsyncOp::Begin), // 71: XAsyncOp::Begin
    static_cast<size_t>(XAsyncOp::DoWork), // 72: XAsyncOp::DoWork
    static_cast<size_t>(XAsyncOp::GetResult), // 73: XAsyncOp::GetResult
    static_cast<size_t>(XAsyncOp::Cancel), // 74: XAsyncOp::Cancel
    static_cast<size_t>(XAsyncOp::Cleanup), // 75: XAsyncOp::Cleanup
    static_cast<size_t>(XTaskQueuePort::Work), // 76: XTaskQueuePort::Work
    static_cast<size_t>(XTaskQueuePort::Completion), // 77: XTaskQueuePort::Completion
    static_cast<size_t>(GameInputKindKeyboard), // 78: GameInputKindKeyboard
    static_cast<size_t>(GameInputKindMouse), // 79: GameInputKindMouse
    static_cast<size_t>(GameInputKindGamepad), // 80: GameInputKindGamepad
    static_cast<size_t>(GameInputAsyncEnumeration), // 81: GameInputAsyncEnumeration
    static_cast<size_t>(GameInputGamepadMenu), // 82: GameInputGamepadMenu
    static_cast<size_t>(GameInputGamepadView), // 83: GameInputGamepadView
    static_cast<size_t>(GameInputGamepadA), // 84: GameInputGamepadA
    static_cast<size_t>(GameInputGamepadB), // 85: GameInputGamepadB
    static_cast<size_t>(GameInputGamepadX), // 86: GameInputGamepadX
    static_cast<size_t>(GameInputGamepadY), // 87: GameInputGamepadY
    static_cast<size_t>(GameInputGamepadDPadUp), // 88: GameInputGamepadDPadUp
    static_cast<size_t>(GameInputGamepadDPadDown), // 89: GameInputGamepadDPadDown
    static_cast<size_t>(GameInputGamepadDPadLeft), // 90: GameInputGamepadDPadLeft
    static_cast<size_t>(GameInputGamepadDPadRight), // 91: GameInputGamepadDPadRight
    static_cast<size_t>(GameInputGamepadLeftShoulder), // 92: GameInputGamepadLeftShoulder
    static_cast<size_t>(GameInputGamepadRightShoulder), // 93: GameInputGamepadRightShoulder
    static_cast<size_t>(GameInputGamepadLeftThumbstick), // 94: GameInputGamepadLeftThumbstick
    static_cast<size_t>(GameInputGamepadRightThumbstick), // 95: GameInputGamepadRightThumbstick
};
extern "C" size_t victory_gdk_fact(uint32_t id) noexcept {
    return id < sizeof(facts) / sizeof(facts[0]) ? facts[id] : SIZE_MAX;
}
extern "C" uint32_t victory_gdk_edition() noexcept { return _GRDK_EDITION; }

// Use the SDK's function-pointer types, rather than redeclaring its ABI.
struct Api {
    decltype(&XTaskQueueCreate) create;
    decltype(&XTaskQueueCloseHandle) close;
    decltype(&XTaskQueueDispatch) dispatch;
    decltype(&XTaskQueueSubmitDelayedCallback) submit;
    decltype(&XTaskQueueTerminate) terminate;
    decltype(&XAsyncBegin) begin;
    decltype(&XAsyncComplete) complete;
    decltype(&XAsyncGetStatus) status;
    decltype(&XAsyncGetResultSize) size;
    decltype(&XAsyncGetResult) result;
    decltype(&XAsyncCancel) cancel;
};
struct State { uint32_t calls = 0, completions = 0, cleanups = 0, terminated = 0; };
static void CALLBACK work(void* ctx, bool canceled) {
    auto s = static_cast<State*>(ctx);
    s->calls += canceled ? 100 : 1;
}
static void CALLBACK done(XAsyncBlock* block) {
    ++static_cast<State*>(block->context)->completions;
}
static void CALLBACK terminated(void* ctx) { ++static_cast<State*>(ctx)->terminated; }
static HRESULT CALLBACK provider(XAsyncOp op, const XAsyncProviderData* data) {
    auto s = static_cast<State*>(data->context);
    if (op == XAsyncOp::GetResult) *static_cast<uint32_t*>(data->buffer) = 0x12345678;
    if (op == XAsyncOp::Cleanup) ++s->cleanups;
    return S_OK;
}
// Cross-language conformance test. Calls only our layer through the supplied
// table, with real SDK types and a C++-allocated XAsyncBlock; never signs in,
// contacts services, initializes the Microsoft runtime, or starts title code.
extern "C" uint32_t victory_gdk_roundtrip(const Api* a) noexcept {
    State s;
    XTaskQueueHandle q = nullptr;
    if (a->create(XTaskQueueDispatchMode::Manual, XTaskQueueDispatchMode::Manual, &q) != S_OK) return 1;
    struct Guard { const Api* a; XTaskQueueHandle q; ~Guard() { a->close(q); } } guard{a, q};
    if (a->submit(q, XTaskQueuePort::Work, 0, &s, work) != S_OK) return 2;
    if (s.calls != 0 || a->dispatch(q, XTaskQueuePort::Completion, 0)) return 3;
    if (!a->dispatch(q, XTaskQueuePort::Work, 0) || s.calls != 1) return 4;
    if (a->dispatch(q, XTaskQueuePort::Work, 0)) return 5;
    XAsyncBlock block{};
    block.queue = q; block.context = &s; block.callback = done;
    if (a->begin(&block, &s, &s, "VIctory GDK ABI test", provider) != S_OK) return 6;
    // Keep callback contexts alive even if an assertion below fails.
    struct AsyncGuard {
        const Api* a; XAsyncBlock* b; XTaskQueueHandle q;
        ~AsyncGuard() {
            a->cancel(b);
            while (a->dispatch(q, XTaskQueuePort::Completion, 0)) {}
        }
    } asyncGuard{a, &block, q};
    if (a->status(&block, false) != E_PENDING) return 7;
    a->complete(&block, S_OK, sizeof(uint32_t));
    if (a->status(&block, false) != S_OK || s.completions != 0) return 8;
    if (!a->dispatch(q, XTaskQueuePort::Completion, 0) || s.completions != 1) return 9;
    size_t size = 0, used = 0;
    uint32_t value = 0;
    if (a->size(&block, &size) != S_OK || size != sizeof(value)) return 10;
    if (a->result(&block, &s, 1, &value, &used) != HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER)) return 11;
    if (a->result(&block, &s, sizeof(value), &value, &used) != S_OK) return 12;
    if (value != 0x12345678 || used != sizeof(value) || s.cleanups != 1) return 13;
    if (a->terminate(q, true, &s, terminated) != S_OK || s.terminated != 1) return 14;
    if (a->submit(q, XTaskQueuePort::Work, 0, &s, work) != E_ABORT) return 15;
    return 0;
}
