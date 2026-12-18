#import <Foundation/Foundation.h>
#import <AVFoundation/AVFoundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <WebKit/WebKit.h>

static void santweb_invoke_bool_setter(id target, NSString *selectorName, BOOL value) {
    if (!target || !selectorName) return;
    SEL sel = NSSelectorFromString(selectorName);
    if (![target respondsToSelector:sel]) return;
    NSMethodSignature *sig = [target methodSignatureForSelector:sel];
    if (!sig) return;
    NSInvocation *inv = [NSInvocation invocationWithMethodSignature:sig];
    [inv setSelector:sel];
    [inv setTarget:target];
    [inv setArgument:&value atIndex:2];
    [inv invoke];
}

void santweb_macos_configure_webview(void *wkwebview_ptr) {
    if (!wkwebview_ptr) return;
    WKWebView *webView = (__bridge WKWebView *)wkwebview_ptr;
    WKWebViewConfiguration *config = webView.configuration;
    if (!config) return;

    WKPreferences *prefs = config.preferences;
    if (prefs) {
        santweb_invoke_bool_setter(prefs, @"setElementFullscreenEnabled:", YES);
        santweb_invoke_bool_setter(prefs, @"_setScreenCaptureEnabled:", YES);
    }
}

void santweb_macos_request_media_permissions(void) {
    AVAuthorizationStatus audioStatus =
        [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
    if (audioStatus == AVAuthorizationStatusNotDetermined) {
        [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio
                                 completionHandler:^(BOOL granted) {
                                     (void)granted;
                                 }];
    }

    AVAuthorizationStatus videoStatus =
        [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo];
    if (videoStatus == AVAuthorizationStatusNotDetermined) {
        [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo
                                 completionHandler:^(BOOL granted) {
                                     (void)granted;
                                 }];
    }

    if (!CGPreflightScreenCaptureAccess()) {
        CGRequestScreenCaptureAccess();
    }
}
