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

/// Terapkan WKContentRuleList native WebKit (network ad/tracker blocking + third-party cookie blocking)
/// ke WKWebView macOS agar proteksi bekerja di level mesin WebKit, bukan sekadar JS kosmetik.
void santweb_macos_apply_content_rules(void *wkwebview_ptr, const char *rules_json) {
    if (!wkwebview_ptr || !rules_json) return;
    WKWebView *webView = (__bridge WKWebView *)wkwebview_ptr;
    NSString *jsonStr = [NSString stringWithUTF8String:rules_json];
    if (!jsonStr || jsonStr.length == 0) return;

    WKUserContentController *ucc = webView.configuration.userContentController;
    if (!ucc) return;

    [[WKContentRuleListStore defaultStore]
        compileContentRuleListForIdentifier:@"com.santweb.shield.rules"
                     encodedContentRuleList:jsonStr
                          completionHandler:^(WKContentRuleList *ruleList, NSError *error) {
                              if (error || !ruleList) return;
                              dispatch_async(dispatch_get_main_queue(), ^{
                                  [ucc removeAllContentRuleLists];
                                  [ucc addContentRuleList:ruleList];
                              });
                          }];
}

/// Meminta SATU izin OS spesifik (0 = kamera, 1 = mikrofon, 2 = screen capture)
/// HANYA setelah pengguna menyetujui dialog izin SantWeb secara eksplisit.
/// Tidak pernah dipicu otomatis berdasarkan daftar domain.
void santweb_macos_request_single_permission(int kind) {
    if (kind == 0) {
        AVAuthorizationStatus status =
            [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeVideo];
        if (status == AVAuthorizationStatusNotDetermined) {
            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeVideo
                                     completionHandler:^(BOOL granted) {
                                         (void)granted;
                                     }];
        }
    } else if (kind == 1) {
        AVAuthorizationStatus status =
            [AVCaptureDevice authorizationStatusForMediaType:AVMediaTypeAudio];
        if (status == AVAuthorizationStatusNotDetermined) {
            [AVCaptureDevice requestAccessForMediaType:AVMediaTypeAudio
                                     completionHandler:^(BOOL granted) {
                                         (void)granted;
                                     }];
        }
    } else if (kind == 2) {
        if (!CGPreflightScreenCaptureAccess()) {
            CGRequestScreenCaptureAccess();
        }
    }
}
