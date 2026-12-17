#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
#import <WebKit/WebKit.h>
#include <stdbool.h>

static void *kSantWebProgressContext = &kSantWebProgressContext;

@interface SantWebIOSManager : NSObject <WKNavigationDelegate, WKUIDelegate>
@property (nonatomic, strong) NSMutableDictionary<NSString *, WKWebView *> *webviews;
@property (nonatomic, strong) NSMutableArray<NSString *> *lruOrder;
@property (nonatomic, strong, nullable) UIView *hostContainer;
@property (nonatomic, strong, nullable) UIProgressView *progressBar;
@property (nonatomic, strong, nullable) NSLayoutConstraint *topConstraint;
@property (nonatomic, strong, nullable) NSLayoutConstraint *bottomConstraint;
@property (nonatomic, copy, nullable) NSString *activeTabId;
@property (nonatomic, assign) BOOL overlayHidden;
@property (nonatomic, assign) CGFloat topInset;
@property (nonatomic, assign) CGFloat bottomInset;
+ (instancetype)shared;
@end

@implementation SantWebIOSManager

+ (instancetype)shared {
    static SantWebIOSManager *instance = nil;
    static dispatch_once_t onceToken;
    dispatch_once(&onceToken, ^{
        instance = [[SantWebIOSManager alloc] init];
    });
    return instance;
}

- (instancetype)init {
    self = [super init];
    if (self) {
        _webviews = [NSMutableDictionary dictionary];
        _lruOrder = [NSMutableArray array];
        _overlayHidden = YES;
        _topInset = 54.0;
        _bottomInset = 76.0;
    }
    return self;
}

- (nullable UIView *)rootWindowView {
    UIWindow *targetWindow = nil;
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if (![scene isKindOfClass:[UIWindowScene class]]) continue;
        UIWindowScene *windowScene = (UIWindowScene *)scene;
        for (UIWindow *win in windowScene.windows) {
            if (win.isKeyWindow) {
                targetWindow = win;
                break;
            }
        }
        if (!targetWindow && windowScene.windows.count > 0) {
            targetWindow = windowScene.windows.firstObject;
        }
        if (targetWindow) break;
    }
    if (!targetWindow) return nil;
    return targetWindow.rootViewController.view ?: targetWindow;
}

- (nullable UIView *)ensureHostContainer {
    UIView *root = [self rootWindowView];
    if (!root) return nil;

    if (!self.hostContainer || self.hostContainer.superview != root) {
        [self.hostContainer removeFromSuperview];

        UIView *host = [[UIView alloc] initWithFrame:CGRectZero];
        host.translatesAutoresizingMaskIntoConstraints = NO;
        host.backgroundColor = [UIColor systemBackgroundColor];
        host.clipsToBounds = YES;
        host.hidden = YES;
        host.userInteractionEnabled = NO;
        [root addSubview:host];

        UILayoutGuide *safe = root.safeAreaLayoutGuide;
        self.topConstraint = [host.topAnchor constraintEqualToAnchor:safe.topAnchor constant:self.topInset];
        self.bottomConstraint = [host.bottomAnchor constraintEqualToAnchor:safe.bottomAnchor constant:-self.bottomInset];

        [NSLayoutConstraint activateConstraints:@[
            self.topConstraint,
            self.bottomConstraint,
            [host.leadingAnchor constraintEqualToAnchor:root.leadingAnchor],
            [host.trailingAnchor constraintEqualToAnchor:root.trailingAnchor],
        ]];

        UIProgressView *bar = [[UIProgressView alloc] initWithProgressViewStyle:UIProgressViewStyleBar];
        bar.translatesAutoresizingMaskIntoConstraints = NO;
        bar.trackTintColor = [UIColor clearColor];
        bar.progressTintColor = [UIColor colorWithRed:0.22 green:0.78 blue:0.96 alpha:1.0];
        bar.hidden = YES;
        [host addSubview:bar];

        [NSLayoutConstraint activateConstraints:@[
            [bar.topAnchor constraintEqualToAnchor:host.topAnchor],
            [bar.leadingAnchor constraintEqualToAnchor:host.leadingAnchor],
            [bar.trailingAnchor constraintEqualToAnchor:host.trailingAnchor],
            [bar.heightAnchor constraintEqualToConstant:2.5],
        ]];

        self.hostContainer = host;
        self.progressBar = bar;
    } else {
        self.topConstraint.constant = self.topInset;
        self.bottomConstraint.constant = -self.bottomInset;
    }

    return self.hostContainer;
}

- (void)detachWebView:(WKWebView *)wv {
    @try {
        [wv removeObserver:self forKeyPath:@"estimatedProgress" context:kSantWebProgressContext];
    } @catch (NSException *exception) {
        // ignore if observer was not attached
    }
    [wv stopLoading];
    [wv removeFromSuperview];
}

- (void)touchLRU:(NSString *)tabId {
    [self.lruOrder removeObject:tabId];
    [self.lruOrder addObject:tabId];
    while (self.lruOrder.count > 3) {
        NSString *oldest = self.lruOrder.firstObject;
        if ([oldest isEqualToString:self.activeTabId]) {
            if (self.lruOrder.count > 1) {
                oldest = self.lruOrder[1];
            } else {
                break;
            }
        }
        [self.lruOrder removeObject:oldest];
        WKWebView *wv = self.webviews[oldest];
        if (wv) {
            [self detachWebView:wv];
            [self.webviews removeObjectForKey:oldest];
        }
    }
}

- (void)handlePullToRefresh:(UIRefreshControl *)refresh {
    WKWebView *active = self.activeTabId ? self.webviews[self.activeTabId] : nil;
    if (active) {
        [active reload];
    }
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(0.55 * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        [refresh endRefreshing];
    });
}

- (WKWebView *)ensureWebViewForTab:(NSString *)tabId isPrivate:(BOOL)isPrivate {
    WKWebView *existing = self.webviews[tabId];
    if (existing) {
        [self touchLRU:tabId];
        return existing;
    }

    UIView *host = [self ensureHostContainer];

    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    config.allowsInlineMediaPlayback = YES;
    config.websiteDataStore = isPrivate
        ? [WKWebsiteDataStore nonPersistentDataStore]
        : [WKWebsiteDataStore defaultDataStore];

    WKWebView *wv = [[WKWebView alloc] initWithFrame:CGRectZero configuration:config];
    wv.translatesAutoresizingMaskIntoConstraints = NO;
    wv.navigationDelegate = self;
    wv.UIDelegate = self;
    wv.allowsBackForwardNavigationGestures = YES;
    wv.backgroundColor = [UIColor systemBackgroundColor];
    wv.opaque = YES;
    wv.hidden = YES;
    wv.userInteractionEnabled = NO;

    UIRefreshControl *refresh = [[UIRefreshControl alloc] init];
    [refresh addTarget:self action:@selector(handlePullToRefresh:) forControlEvents:UIControlEventValueChanged];
    wv.scrollView.refreshControl = refresh;

    [wv addObserver:self
         forKeyPath:@"estimatedProgress"
            options:NSKeyValueObservingOptionNew
            context:kSantWebProgressContext];

    if (host) {
        [host insertSubview:wv belowSubview:self.progressBar];
        [NSLayoutConstraint activateConstraints:@[
            [wv.topAnchor constraintEqualToAnchor:host.topAnchor],
            [wv.bottomAnchor constraintEqualToAnchor:host.bottomAnchor],
            [wv.leadingAnchor constraintEqualToAnchor:host.leadingAnchor],
            [wv.trailingAnchor constraintEqualToAnchor:host.trailingAnchor],
        ]];
    }

    self.webviews[tabId] = wv;
    [self touchLRU:tabId];
    return wv;
}

- (void)syncVisibility {
    UIView *host = [self ensureHostContainer];
    if (!host) return;

    BOOL showHost = (!self.overlayHidden && self.activeTabId != nil && self.webviews[self.activeTabId] != nil);
    host.hidden = !showHost;
    host.userInteractionEnabled = showHost;

    if (showHost && host.superview) {
        [host.superview bringSubviewToFront:host];
    }

    for (NSString *tid in self.webviews) {
        WKWebView *wv = self.webviews[tid];
        BOOL isActive = (showHost && [tid isEqualToString:self.activeTabId]);
        wv.hidden = !isActive;
        wv.userInteractionEnabled = isActive;
        if (isActive && self.progressBar) {
            [host bringSubviewToFront:self.progressBar];
        }
    }

    if (!showHost && self.progressBar) {
        self.progressBar.hidden = YES;
    }
}

- (void)observeValueForKeyPath:(NSString *)keyPath
                      ofObject:(id)object
                        change:(NSDictionary<NSKeyValueChangeKey,id> *)change
                       context:(void *)context {
    if (context == kSantWebProgressContext && [keyPath isEqualToString:@"estimatedProgress"]) {
        WKWebView *wv = (WKWebView *)object;
        WKWebView *active = self.activeTabId ? self.webviews[self.activeTabId] : nil;
        if (wv != active || !self.progressBar) return;
        float progress = (float)wv.estimatedProgress;
        dispatch_async(dispatch_get_main_queue(), ^{
            self.progressBar.hidden = (progress >= 1.0f || self.overlayHidden);
            [self.progressBar setProgress:progress animated:YES];
        });
        return;
    }
    [super observeValueForKeyPath:keyPath ofObject:object change:change context:context];
}

- (void)webView:(WKWebView *)webView didFinishNavigation:(WKNavigation *)navigation {
    [webView.scrollView.refreshControl endRefreshing];
    if (self.progressBar) {
        self.progressBar.hidden = YES;
    }
}

- (void)webView:(WKWebView *)webView didFailProvisionalNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    [webView.scrollView.refreshControl endRefreshing];
    if (error.code == NSURLErrorCancelled) return;
    NSString *msg = [error.localizedDescription stringByReplacingOccurrencesOfString:@"<" withString:@"&lt;"];
    NSString *html = [NSString stringWithFormat:
        @"<!doctype html><html><head><meta name='viewport' content='width=device-width,initial-scale=1'>"
        "<style>body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;"
        "background:#0f172a;color:#e2e8f0;font-family:-apple-system,sans-serif;padding:24px;text-align:center}"
        ".card{max-width:340px;padding:20px;border-radius:18px;background:#1e293b;border:1px solid rgba(255,255,255,.12)}"
        "h3{margin:0 0 8px;font-size:17px}p{margin:0 0 16px;font-size:13px;color:#94a3b8;line-height:1.5}"
        "button{border:none;border-radius:10px;padding:10px 18px;background:#38bdf8;color:#082f49;font-weight:700;font-size:14px}</style>"
        "</head><body><div class='card'><h3>Halaman Gagal Dimuat</h3><p>%@</p>"
        "<button onclick='location.reload()'>Coba Lagi</button></div></body></html>", msg];
    [webView loadHTMLString:html baseURL:nil];
}

- (nullable WKWebView *)webView:(WKWebView *)webView
 createWebViewWithConfiguration:(WKWebViewConfiguration *)configuration
            forNavigationAction:(WKNavigationAction *)navigationAction
                 windowFeatures:(WKWindowFeatures *)windowFeatures {
    if (!navigationAction.targetFrame.isMainFrame && navigationAction.request.URL) {
        [webView loadRequest:navigationAction.request];
    }
    return nil;
}

@end

void santweb_ios_navigate(const char *tab_id, const char *url_str, bool is_private, double top_inset, double bottom_inset) {
    if (!tab_id || !url_str) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    NSString *urlString = [NSString stringWithUTF8String:url_str];
    dispatch_async(dispatch_get_main_queue(), ^{
        SantWebIOSManager *mgr = [SantWebIOSManager shared];
        mgr.topInset = (CGFloat)top_inset;
        mgr.bottomInset = (CGFloat)bottom_inset;
        mgr.activeTabId = tid;
        mgr.overlayHidden = NO;
        WKWebView *wv = [mgr ensureWebViewForTab:tid isPrivate:is_private];
        NSURL *url = [NSURL URLWithString:urlString];
        if (url) {
            [wv loadRequest:[NSURLRequest requestWithURL:url]];
        }
        [mgr syncVisibility];
    });
}

void santweb_ios_show_or_navigate(const char *tab_id, const char *url_str, bool is_private, double top_inset, double bottom_inset) {
    if (!tab_id || !url_str) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    NSString *urlString = [NSString stringWithUTF8String:url_str];
    dispatch_async(dispatch_get_main_queue(), ^{
        SantWebIOSManager *mgr = [SantWebIOSManager shared];
        mgr.topInset = (CGFloat)top_inset;
        mgr.bottomInset = (CGFloat)bottom_inset;
        mgr.activeTabId = tid;
        mgr.overlayHidden = NO;
        BOOL alreadyExists = (mgr.webviews[tid] != nil);
        WKWebView *wv = [mgr ensureWebViewForTab:tid isPrivate:is_private];
        if (!alreadyExists || wv.URL == nil) {
            NSURL *url = [NSURL URLWithString:urlString];
            if (url) {
                [wv loadRequest:[NSURLRequest requestWithURL:url]];
            }
        }
        [mgr syncVisibility];
    });
}

void santweb_ios_hide_all(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        SantWebIOSManager *mgr = [SantWebIOSManager shared];
        mgr.overlayHidden = YES;
        [mgr syncVisibility];
    });
}

void santweb_ios_set_overlay_open(bool open) {
    dispatch_async(dispatch_get_main_queue(), ^{
        SantWebIOSManager *mgr = [SantWebIOSManager shared];
        mgr.overlayHidden = open;
        [mgr syncVisibility];
    });
}

void santweb_ios_close_tab(const char *tab_id) {
    if (!tab_id) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    dispatch_async(dispatch_get_main_queue(), ^{
        SantWebIOSManager *mgr = [SantWebIOSManager shared];
        WKWebView *wv = mgr.webviews[tid];
        if (wv) {
            [mgr detachWebView:wv];
            [mgr.webviews removeObjectForKey:tid];
        }
        [mgr.lruOrder removeObject:tid];
        if ([mgr.activeTabId isEqualToString:tid]) {
            mgr.activeTabId = nil;
        }
        [mgr syncVisibility];
    });
}

void santweb_ios_go_back(const char *tab_id) {
    if (!tab_id) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    dispatch_async(dispatch_get_main_queue(), ^{
        WKWebView *wv = [SantWebIOSManager shared].webviews[tid];
        if (wv && [wv canGoBack]) {
            [wv goBack];
        }
    });
}

void santweb_ios_go_forward(const char *tab_id) {
    if (!tab_id) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    dispatch_async(dispatch_get_main_queue(), ^{
        WKWebView *wv = [SantWebIOSManager shared].webviews[tid];
        if (wv && [wv canGoForward]) {
            [wv goForward];
        }
    });
}

void santweb_ios_reload(const char *tab_id) {
    if (!tab_id) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    dispatch_async(dispatch_get_main_queue(), ^{
        WKWebView *wv = [SantWebIOSManager shared].webviews[tid];
        if (wv) {
            [wv reload];
        }
    });
}

void santweb_ios_stop(const char *tab_id) {
    if (!tab_id) return;
    NSString *tid = [NSString stringWithUTF8String:tab_id];
    dispatch_async(dispatch_get_main_queue(), ^{
        WKWebView *wv = [SantWebIOSManager shared].webviews[tid];
        if (wv) {
            [wv stopLoading];
        }
    });
}

void santweb_ios_clear_data(void) {
    dispatch_async(dispatch_get_main_queue(), ^{
        NSSet<NSString *> *types = [WKWebsiteDataStore allWebsiteDataTypes];
        NSDate *since = [NSDate dateWithTimeIntervalSince1970:0];
        [[WKWebsiteDataStore defaultDataStore] removeDataOfTypes:types modifiedSince:since completionHandler:^{}];
    });
}
