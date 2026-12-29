# KuKu Remote `v0.1.9.054` (2026-12-29)

**Add clickable 64px collapsed Vega icon rail, full-height mobile swipe quick-jump tray, adaptive odd/even bottom bar & page transitions, Tune WAN P2P RTX cache & RTT-aware PLI pacing, fix Android passive screen wake, legacy WebView feedback modal & topbar HUD toggle, Fix birthday-punched NAT UDP RTX/probe reply socket mismatch and frame_ws WAN PLI storms & 2 More Updates**  
*优化桌面 64px 可点击收缩图标轨、移动端内嵌满高左滑快跳、奇偶自适应底栏与页面转场动效、优化广域网 P2P NACK 重传与 PLI 节流、修复 Android 被控锁屏后反复亮屏及旧版 WebView 反馈弹窗与顶栏指标开关、修复 5G 对称 NAT 生日打洞下 UDP RTX/探针回包走错端口与 frame_ws 广域网 PLI 风暴等 5 项更新*

### 🐛 Bug Fixes
- **`remote-ui`**: Fix KuKuVM virtual devices rendering the blue-lightning KuKu Remote logo by restoring the official green-chevron-dot KukuVmLogo across collapsed/expanded rails, flyouts, Bento device illustration, mobile cards, and stage boot card
- **`kuku-remote`**: 1) WAN P2P: expand host UDP RTX cache to 64 frames / 1200ms with dedicated large-IDR pinning (>=48 frags) and scale client PLI / in-flight NACK wait by measured RTT to eliminate WAN PLI storms; 2) Android agent: stop waking sleeping screens on passive IDR/sync-frame requests and immediately release session screen wakelocks on ACTION_SCREEN_OFF; 3) UI & compat: add vh fallbacks before dvh on feedback and core modals for legacy Android WebViews, make desktop topbar HUD toggle control both FPS and speed, and lock metric widths with tabular-nums to prevent floating bar jitter.
- **`kuku-remote`**: 1) Route HostUdpMux UDP_PKT_VIDEO_RTX and UDP_PKT_PROBE_ACK replies through birthday_peer_sockets first so symmetric-NAT birthday-punched sessions receive retransmits on the punched pinhole port, and raise large-frame NACK retry limit to 3; 2) Make frame_ws and LatestRemoteFrameStore gap grace & PLI throttling RTT-aware on WAN, attach UDP_LOSS_HINT on live UDP gap PLIs, and keep WAN FEC active on fec_recovered ACKs.
- **`kuku-remote`**: 1) Idle self-hosted relay fix: poll ws.recv() with 25s Ping keepalive on waiting host slots in kuku-relay to evict closed hosts immediately instead of 55s CLOSE_WAIT; exempt unpaired standby relay sockets from 35s host silence self-close (105s); skip 12.5s LAN fallback under force_relay_only and fast-retry immediate pre-E2EE EOF against unpatched relays; 2) Linux niri DRM capture (PR #126, thanks @YozoraTempest): fix single-output and multi-monitor mosaic absolute pointer mapping; 3) iOS 16 (#127): inject UIWindow safeAreaInsets into --kuku-safe-* on rotate to clear Dynamic Island, deduplicate & coalesce (150ms) display-setting RPCs, remove nested sheet backdrop-filter blur, and handle WKWebView WebContent process termination gracefully.

### ✨ Improvements & Architecture
- **`remote-ui`**: Keep a clickable 64px Vega icon rail when collapsed on desktop (Cmd/Ctrl+B shortcut & tooltip badge, vertical sliding pill, instant right tooltips, Top 4 favorite-starred device quick-switch stack & zero-reflow search flyout); rebuild mobile SwipeableDeviceRow into a full-height recessed WCAG-AA+ 3-tile tray (1-tap contextual File Transfer jump, Manage, Disconnect/Delete with offline disabled state); add 1.75px multi-part animated icons, sliding mobile tab capsule with odd/even adaptive Remote Assist button styling, directional tab slides, zero-remount single-root two-layer parallax Push/Pop in Me settings, and smooth height-interpolated sheet submenus
- **`kuku-remote`**: 1) Use record_initial_relay_fallback_backoff (1.5s/2.2s) across all initial relay fallback paths and tighten frontend silent-upgrade schedule to [3s,6s,15s,45s,120s] so initial 3s P2P upgrade probes are never skipped; 2) Bound WanP2pDirect cold-start to <=4 frames / <=512 KiB / <=30fps for first 4 ACKs with gentler 1.35x/400ms ramp paused on UDP loss or FEC recovery.

### 📋 中文更新说明
- **[优化 · `remote-ui`]** 桌面端侧栏收起改为保留 64px 可点击 Vega 图标导航轨（支持 Cmd/Ctrl+B 快捷键与提示、纵向滑动胶囊、右侧即时提示、Top 4 常用设备星标快切与零重排全部设备检索浮层）；重构移动端设备卡片为 100% 满高内嵌三联快捷左滑槽（高对比度传文件一键带上下文跨页直达、管理、断开/删除及离线禁用态）；补齐 1.75px 多部件几何图标微动效、底部导航栏滑动胶囊与奇偶栏数自适应（四栏/偶数栏远程协助自动对齐同级图标样式，奇数居中栏保留突出按钮）、页面方向感知左右滑移、「我的」一二级稳定单根零重挂双层视差 Push/Pop 及底部抽屉子菜单推拉与高度平滑插值
- **[修复 · `remote-ui`]** 修复虚拟设备（KuKuVM）误用 KuKu 远程蓝色闪电图标的问题，统一替换为官方 KuKuVM 绿色尖括号圆点品牌图标（覆盖 64px 收缩轨、侧边栏、设备检索浮层、工作台插画徽章、移动端卡片与启动舞台）
- **[修复 · `kuku-remote`]** 1) 广域网 P2P：主控端 UDP RTX 缓存扩容至 64 帧 / 1200ms 并固定保留最近大关键帧（>=48 分片），被控/主控双端按实测 RTT 动态调整 PLI 间隔与在途 NACK 等待窗口，避免 5G/跨网丢包下反复触发整帧重传风暴；2) Android 被控端：移除被动关键帧/同步帧请求中的自动亮屏并在收到 ACTION_SCREEN_OFF 时立即释放屏幕唤醒锁，解决锁屏后反复自动亮屏；3) 界面与兼容性：为反馈/登录/节点等弹窗补齐 vh 回退以修复旧版 Android WebView（如小米 8）界面错位，修复桌面端顶栏 FPS 开关同时控制帧率与网速并采用等宽固定槽位消除悬浮栏抖动。
- **[修复 · `kuku-remote`]** 1) 修复 HostUdpMux 回复 UDP_PKT_VIDEO_RTX 与 UDP_PKT_PROBE_ACK 漏查 birthday_peer_sockets 导致对称 NAT 生日打洞会话 NACK 重传被运营商 NAT 丢弃的问题，并将大帧 NACK 重试上限提升至 3 次；2) 为 frame_ws 与 LatestRemoteFrameStore 补齐基于实测 RTT 的广域网重组等待窗口与 PLI 节流，并在 UDP 缺帧触发 PLI 时携带 UDP_LOSS_HINT 联动 QoS 降码率与保活 FEC。
- **[优化 · `kuku-remote`]** 1) 修复首次中继降级路径误用 8s 失败退避导致前端 3s 首轮 P2P 静默升级探针被拒并白等 14s 的问题，统一使用 1.5s/2.2s 宽限并收紧前端退避节奏；2) 为 WanP2pDirect 冷启动首 4 ACK 增加 <=4 帧 / <=512 KiB / <=30fps 渐进爬坡及丢包/FEC 恢复阻断慢启动冲高，消除切入 P2P 后前 30s 抖动。
- **[修复 · `kuku-remote`]** 1) 自建中继空闲首连修复：kuku-relay 新增 host 等待队列实时 ws.recv() 剔除断连与 25s Ping 保活，消除死连接滞留 CLOSE_WAIT 55s 堵队；被控端未配对中继待命通道超时放宽至 105s 不再每 35s 自断；主控端 force_relay_only 下跳过 12.5s 局域网回退并对旧版中继 pre-E2EE EOF 自动秒级重拨；2) Linux niri 宿主（PR #126，感谢 @YozoraTempest）：修复启用 DRM 采集时单屏与多屏拼接画面的绝对指针坐标映射；3) iOS 16 专项修复（#127）：横竖屏切换主动向 WebView 注入安全区变量避免灵动岛遮挡边缘工具栏，画质/帧率切换去重并 150ms 合并防抖、移除抽屉内层嵌套模糊防 GPU 进程卡死，并补充 WKWebView WebContent 异常终止后的优雅恢复。

### 🙏 Community Contributors & Acknowledgements / 社区贡献致谢

- **[@YozoraTempest](https://github.com/YozoraTempest)** ([#126](https://github.com/kukuvm/kuku-remote/pull/126)): Fix single-output and multi-monitor mosaic absolute pointer mapping under Linux niri DRM capture · 修复 Linux niri 宿主启用 DRM 采集时单屏与多屏拼接画面的绝对指针坐标映射

### 📦 Official Build Artifacts & Verification

- **Windows x64**: `KuKu-Remote-windows-x64-setup.exe`, `KuKu-Remote-windows-x64.msi`, `kuku-windows-x64.exe`
- **macOS Apple Silicon (`arm64`)**: `KuKu-Remote-0.1.9.054-arm64.dmg`, `kuku-darwin-arm64`, `kuku-remote-agent-darwin-arm64`
- **macOS Intel (`x86_64`)**: `KuKu-Remote-0.1.9.054-x64.dmg`, `kuku-darwin-x64`, `kuku-remote-agent-darwin-x64`
- **Linux (`x86_64` & `aarch64`)**: `.deb`, `.AppImage`, static `kuku-remote-agent-*`, `kuku-linux-*`
- **Android (`arm64-v8a`, fixed release keystore SHA-256)**: `full`, `controller`, `agent` APKs
- **iOS / iPadOS 14+ (`arm64`)**: `KuKu-Remote-ios-arm64-unsigned.ipa`
- **Verification**: Every binary and Split OTA archive is accompanied by `.sha256`, `SHA256SUMS.txt`, and GitHub Build Provenance Attestation.
