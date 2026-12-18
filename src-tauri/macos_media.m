#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <WebKit/WebKit.h>

void santweb_macos_configure_webview(void *wkwebview_ptr) {
    if (!wkwebview_ptr) return;
    WKWebView *webView = (__bridge WKWebView *)wkwebview_ptr;
    WKWebViewConfiguration *config = webView.configuration;
    if (!config) return;

    WKPreferences *prefs = config.preferences;
    if (prefs) {
        if (@available(macOS 12.3, *)) {
            if ([prefs respondsToSelector:@selector(setElementFullscreenEnabled:)]) {
                prefs.elementFullscreenEnabled = YES;
            }
        }
        SEL screenCaptureSel = NSSelectorFromString(@"_setScreenCaptureEnabled:");
        if ([prefs respondsToSelector:screenCaptureSel]) {
            NSMethodSignature *sig = [prefs methodSignatureForSelector:screenCaptureSel];
            if (sig) {
                NSInvocation *inv = [NSInvocation invocationWithMethodSignature:sig];
                [inv setSelector:screenCaptureSel];
                [inv setTarget:prefs];
                BOOL enabled = YES;
                [inv setArgument:&enabled atIndex:2];
                [inv invoke];
            }
        }
    }
}

void santweb_macos_request_screen_capture_access(void) {
    if (@available(macOS 10.15, *)) {
        if (!CGPreflightScreenCaptureAccess()) {
            CGRequestScreenCaptureAccess();
        }
    }
}
