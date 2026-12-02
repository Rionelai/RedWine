//! Shared Windows GDK ABI validation, compiled from the local SDK.
//! This does not link Xbox drivers or delegate title services to PC accounts.
use crate::modules::{gameinput, xasync, xgameruntime, xgamesave, xpackage, xsystem};
use std::mem::{align_of, offset_of, size_of};

unsafe extern "C" {
    fn victory_gdk_fact(id: u32) -> usize;
    fn victory_gdk_edition() -> u32;
}

/// Edition whose installed headers compiled the native adapter.
pub fn edition() -> u32 {
    // SAFETY: no arguments or side effects in our native adapter.
    unsafe { victory_gdk_edition() }
}

/// Check sizes, alignments and every field of the shared structures covered by
/// the native adapter. Runs before any title loading in a GDK-enabled build.
pub fn validate() -> Result<(), String> {
    let common = [
        (0, "GUID.size", size_of::<xgameruntime::Guid>()),
        (1, "GUID.align", align_of::<xgameruntime::Guid>()),
        (2, "GUID.Data1", offset_of!(xgameruntime::Guid, data1)),
        (3, "GUID.Data2", offset_of!(xgameruntime::Guid, data2)),
        (4, "GUID.Data3", offset_of!(xgameruntime::Guid, data3)),
        (5, "GUID.Data4", offset_of!(xgameruntime::Guid, data4)),
        (6, "XAsyncBlock.size", size_of::<xasync::AsyncBlock>()),
        (7, "XAsyncBlock.align", align_of::<xasync::AsyncBlock>()),
        (
            8,
            "XAsyncBlock.queue",
            offset_of!(xasync::AsyncBlock, queue),
        ),
        (
            9,
            "XAsyncBlock.context",
            offset_of!(xasync::AsyncBlock, context),
        ),
        (
            10,
            "XAsyncBlock.callback",
            offset_of!(xasync::AsyncBlock, callback),
        ),
        (
            11,
            "XAsyncBlock.internal",
            offset_of!(xasync::AsyncBlock, internal),
        ),
        (
            12,
            "XAsyncProviderData.size",
            size_of::<xasync::ProviderData>(),
        ),
        (
            13,
            "XAsyncProviderData.align",
            align_of::<xasync::ProviderData>(),
        ),
        (
            14,
            "XAsyncProviderData.async",
            offset_of!(xasync::ProviderData, block),
        ),
        (
            15,
            "XAsyncProviderData.bufferSize",
            offset_of!(xasync::ProviderData, buffer_size),
        ),
        (
            16,
            "XAsyncProviderData.buffer",
            offset_of!(xasync::ProviderData, buffer),
        ),
        (
            17,
            "XAsyncProviderData.context",
            offset_of!(xasync::ProviderData, context),
        ),
        (18, "XVersion.size", size_of::<xsystem::Version>()),
        (19, "XVersion.align", align_of::<xsystem::Version>()),
        (20, "XVersion.major", offset_of!(xsystem::Version, major)),
        (21, "XVersion.minor", offset_of!(xsystem::Version, minor)),
        (22, "XVersion.build", offset_of!(xsystem::Version, build)),
        (
            23,
            "XVersion.revision",
            offset_of!(xsystem::Version, revision),
        ),
        (
            24,
            "XSystemAnalyticsInfo.size",
            size_of::<xsystem::AnalyticsInfo>(),
        ),
        (
            25,
            "XSystemAnalyticsInfo.align",
            align_of::<xsystem::AnalyticsInfo>(),
        ),
        (
            26,
            "XSystemAnalyticsInfo.osVersion",
            offset_of!(xsystem::AnalyticsInfo, os),
        ),
        (
            27,
            "XSystemAnalyticsInfo.hostingOsVersion",
            offset_of!(xsystem::AnalyticsInfo, hosting_os),
        ),
        (
            28,
            "XSystemAnalyticsInfo.family",
            offset_of!(xsystem::AnalyticsInfo, family),
        ),
        (
            29,
            "XSystemAnalyticsInfo.form",
            offset_of!(xsystem::AnalyticsInfo, form),
        ),
        (
            30,
            "XPackageInstallationProgress.size",
            size_of::<xpackage::Progress>(),
        ),
        (
            31,
            "XPackageInstallationProgress.align",
            align_of::<xpackage::Progress>(),
        ),
        (
            32,
            "XPackageInstallationProgress.totalBytes",
            offset_of!(xpackage::Progress, total_bytes),
        ),
        (
            33,
            "XPackageInstallationProgress.installedBytes",
            offset_of!(xpackage::Progress, installed_bytes),
        ),
        (
            34,
            "XPackageInstallationProgress.launchBytes",
            offset_of!(xpackage::Progress, launch_bytes),
        ),
        (
            35,
            "XPackageInstallationProgress.launchable",
            offset_of!(xpackage::Progress, launchable),
        ),
        (
            36,
            "XPackageInstallationProgress.completed",
            offset_of!(xpackage::Progress, completed),
        ),
        (
            37,
            "XGameSaveContainerInfo.size",
            size_of::<xgamesave::ContainerInfo>(),
        ),
        (
            38,
            "XGameSaveContainerInfo.align",
            align_of::<xgamesave::ContainerInfo>(),
        ),
        (
            39,
            "XGameSaveContainerInfo.name",
            offset_of!(xgamesave::ContainerInfo, name),
        ),
        (
            40,
            "XGameSaveContainerInfo.displayName",
            offset_of!(xgamesave::ContainerInfo, display_name),
        ),
        (
            41,
            "XGameSaveContainerInfo.blobCount",
            offset_of!(xgamesave::ContainerInfo, blob_count),
        ),
        (
            42,
            "XGameSaveContainerInfo.totalSize",
            offset_of!(xgamesave::ContainerInfo, total_size),
        ),
        (
            43,
            "XGameSaveContainerInfo.lastModifiedTime",
            offset_of!(xgamesave::ContainerInfo, last_modified),
        ),
        (
            44,
            "XGameSaveContainerInfo.needsSync",
            offset_of!(xgamesave::ContainerInfo, needs_sync),
        ),
        (
            45,
            "XGameSaveBlobInfo.size",
            size_of::<xgamesave::BlobInfo>(),
        ),
        (
            46,
            "XGameSaveBlobInfo.align",
            align_of::<xgamesave::BlobInfo>(),
        ),
        (
            47,
            "XGameSaveBlobInfo.name",
            offset_of!(xgamesave::BlobInfo, name),
        ),
        (
            48,
            "XGameSaveBlobInfo.size",
            offset_of!(xgamesave::BlobInfo, size),
        ),
    ];
    let mut errors = Vec::new();
    for (id, name, ours) in common
        .into_iter()
        .chain(gameinput::gdk_abi())
        .chain(xasync::gdk_abi())
    {
        // SAFETY: bounds checked by the native adapter.
        let sdk = unsafe { victory_gdk_fact(id) };
        if sdk != ours {
            errors.push(format!("{name}: VIctory={ours}, SDK={sdk}"));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "GDK {} ABI mismatch: {}",
            edition(),
            errors.join("; ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::c_void;
    use xasync::{AsyncBlock, ProviderData, Queue};
    type Callback = extern "system" fn(*mut c_void, bool);
    type Completion = extern "system" fn(*mut c_void);
    type Provider = extern "system" fn(u32, *const ProviderData) -> i32;

    // The native side declares each pointer with decltype(&GDKFunction).
    #[repr(C)]
    struct Api {
        create: extern "system" fn(u32, u32, *mut *const Queue) -> i32,
        close: extern "system" fn(*const Queue),
        dispatch: extern "system" fn(*const Queue, u32, u32) -> bool,
        submit: extern "system" fn(*const Queue, u32, u32, *mut c_void, Option<Callback>) -> i32,
        terminate: extern "system" fn(*const Queue, bool, *mut c_void, Option<Completion>) -> i32,
        begin: extern "system" fn(
            *mut AsyncBlock,
            *mut c_void,
            *const c_void,
            *const u8,
            Option<Provider>,
        ) -> i32,
        complete: extern "system" fn(*mut AsyncBlock, i32, usize),
        status: extern "system" fn(*mut AsyncBlock, bool) -> i32,
        size: extern "system" fn(*mut AsyncBlock, *mut usize) -> i32,
        result: extern "system" fn(
            *mut AsyncBlock,
            *const c_void,
            usize,
            *mut c_void,
            *mut usize,
        ) -> i32,
        cancel: extern "system" fn(*mut AsyncBlock),
    }
    extern "system" fn create(w: u32, c: u32, o: *mut *const Queue) -> i32 {
        xasync::XTaskQueueCreate(w, c, o)
    }
    extern "system" fn close(q: *const Queue) {
        xasync::XTaskQueueCloseHandle(q)
    }
    extern "system" fn dispatch(q: *const Queue, p: u32, t: u32) -> bool {
        xasync::XTaskQueueDispatch(q, p, t)
    }
    extern "system" fn submit(
        q: *const Queue,
        p: u32,
        t: u32,
        c: *mut c_void,
        f: Option<Callback>,
    ) -> i32 {
        xasync::XTaskQueueSubmitDelayedCallback(q, p, t, c, f)
    }
    extern "system" fn terminate(
        q: *const Queue,
        w: bool,
        c: *mut c_void,
        f: Option<Completion>,
    ) -> i32 {
        xasync::XTaskQueueTerminate(q, w, c, f)
    }
    extern "system" fn begin(
        b: *mut AsyncBlock,
        c: *mut c_void,
        i: *const c_void,
        n: *const u8,
        p: Option<Provider>,
    ) -> i32 {
        xasync::XAsyncBegin(b, c, i, n, p)
    }
    extern "system" fn complete(b: *mut AsyncBlock, h: i32, n: usize) {
        xasync::XAsyncComplete(b, h, n)
    }
    extern "system" fn status(b: *mut AsyncBlock, w: bool) -> i32 {
        xasync::XAsyncGetStatus(b, w)
    }
    extern "system" fn size(b: *mut AsyncBlock, n: *mut usize) -> i32 {
        xasync::XAsyncGetResultSize(b, n)
    }
    extern "system" fn result(
        b: *mut AsyncBlock,
        i: *const c_void,
        n: usize,
        o: *mut c_void,
        u: *mut usize,
    ) -> i32 {
        xasync::XAsyncGetResult(b, i, n, o, u)
    }
    extern "system" fn cancel(b: *mut AsyncBlock) {
        xasync::XAsyncCancel(b)
    }
    unsafe extern "C" {
        fn victory_gdk_roundtrip(api: *const Api) -> u32;
    }

    #[test]
    fn installed_gdk_layouts_match() {
        validate().unwrap();
    }

    #[test]
    fn cpp_gdk_caller_roundtrips_queue_and_async_result() {
        validate().unwrap();
        let api = Api {
            create,
            close,
            dispatch,
            submit,
            terminate,
            begin,
            complete,
            status,
            size,
            result,
            cancel,
        };
        // SAFETY: the table and callbacks remain valid for the synchronous
        // native test, which dispatches all work before closing its queue.
        let step = unsafe { victory_gdk_roundtrip(&api) };
        assert_eq!(step, 0, "GDK C++ roundtrip failed at step {step}");
    }

    #[test]
    fn native_fact_bounds_are_checked() {
        // SAFETY: the adapter rejects all out-of-range ids.
        assert_eq!(unsafe { victory_gdk_fact(u32::MAX) }, usize::MAX);
    }
}
