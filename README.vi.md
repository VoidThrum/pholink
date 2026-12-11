# PhoLink

<p>
  <a href="https://github.com/VoidThrum/pholink/releases/latest"><img src="https://img.shields.io/github/v/release/VoidThrum/pholink?label=release" alt="Bản phát hành mới nhất"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue" alt="Giấy phép: GPL-3.0-or-later"></a>
  <a href="https://github.com/VoidThrum/pholink/releases"><img src="https://img.shields.io/github/downloads/VoidThrum/pholink/total?label=downloads" alt="Lượt tải"></a>
  <a href="https://github.com/VoidThrum/pholink/stargazers"><img src="https://img.shields.io/github/stars/VoidThrum/pholink?label=stars" alt="Sao"></a>
</p>

[English](README.md) · [GitHub](https://github.com/VoidThrum/pholink) · [Tải về](https://github.com/VoidThrum/pholink/releases) · [Báo lỗi](https://github.com/VoidThrum/pholink/issues)

PhoLink cho bạn điều khiển một máy tính từ trình duyệt web, khi hai thiết bị cùng mạng LAN hoặc VPN. Bạn cài nó trên máy muốn điều khiển. Thiết bị còn lại chỉ cần một trình duyệt, không có máy chủ hay tài khoản nào phải lập.

> PhoLink phát triển từ [Lunaris](https://github.com/collyn/lunaris) 0.8.10 của Nguyen Tien Huy ([@collyn](https://github.com/collyn)) và sẽ không có nếu thiếu dự án đó. Đây là một bản fork độc lập: tác giả gốc không phát hành hay duy trì nó, nên lỗi của PhoLink hãy báo ở đây.

## Kế thừa từ Lunaris

PhoLink bắt đầu từ Lunaris 0.8.10 và giữ những gì Nguyen Tien Huy đã xây bên dưới: chụp và mã hóa hình ([lunaris-media](https://github.com/collyn/lunaris-media)), truyền hình qua WebRTC cùng cách nhịp gói và chỉnh chất lượng, chuột và bàn phím, dịch vụ Windows, dịch vụ chụp màn hình Wayland và kênh giữa agent với cửa sổ. Phần lớn mã đó vẫn là của anh ấy, chỉ sửa ở chỗ PhoLink cần.

Trên nền đó, PhoLink đi theo hướng đơn giản hơn, cho một người và các máy của chính họ: một gói cài trên máy được điều khiển, một trình duyệt trên thiết bị kia, một link và sáu chữ số để thêm thiết bị, và một cửa sổ nhỏ có phần cài đặt sau biểu tượng bánh răng. Mã riêng của PhoLink gồm trang trong trình duyệt, việc ghép đôi và đăng nhập, kết nối trực tiếp từ trang trên GitHub, passkey, terminal, nhật ký, thiết bị chỉ được xem, bật giúp máy khác, nhận file và gần như toàn bộ cửa sổ.

Lunaris vẫn đi theo những hướng khác, như quản lý nhiều máy và nhiều người dùng, và do tác giả phát triển tại [collyn/lunaris](https://github.com/collyn/lunaris).

## Cách dùng

1. Cài PhoLink trên máy muốn điều khiển, lấy từ [trang phát hành](https://github.com/VoidThrum/pholink/releases). Trên Ubuntu 24.04+, Mint 22+ hoặc Debian 13+: `sudo apt install ./pholink_<phiên bản>_amd64.deb`. Trên Windows, chạy bộ cài `.exe`. Chưa ai thử bản Windows trên máy thật.
2. Mở PhoLink từ menu và bấm "Cho máy khác điều khiển". Windows sẽ hỏi quyền quản trị trước. Link đã nằm trong clipboard.

   <img src="docs/images/1-ready.png" width="300" alt="Cửa sổ PhoLink, sẵn sàng"> <img src="docs/images/2-link.png" width="300" alt="Cửa sổ sau khi đã copy link">

3. Gửi link sang thiết bị kia qua chat hoặc thư và mở nó bằng Chrome. Nếu trình duyệt hỏi thì cho phép truy cập mạng cục bộ. Thiết bị đó sẽ hiện sáu chữ số.

   <img src="docs/images/3-number.png" width="220" alt="Sáu chữ số trên thiết bị kia">

4. Nếu cửa sổ trên máy thứ nhất hiện cùng các chữ số, bấm "Cho phép" ở đó. Sau đó nói trên thiết bị kia rằng bạn đã cho phép và hai bên giống nhau.

   <img src="docs/images/4-allow.png" width="300" alt="Cửa sổ hỏi có cho phép thiết bị không">

Cửa sổ cho biết ai đang điều khiển. Ở đó bạn có thể nhắn cho thiết bị ấy, hoặc kết thúc phiên bằng "Ngắt".

<img src="docs/images/5-controlled.png" width="300" alt="Cửa sổ khi có thiết bị đang điều khiển">

Sau đó, mở [voidthrum.github.io/pholink](https://voidthrum.github.io/pholink/) trên thiết bị kia, chọn máy và gõ mật khẩu của máy.

<img src="docs/images/9-computers.png" width="220" alt="Danh sách máy"> <img src="docs/images/10-password.png" width="220" alt="Trang hỏi mật khẩu">

### Vân tay thay mật khẩu

Trên trang ở GitHub, một thiết bị có thể được nhớ trong 30 ngày. Mở PhoLink trên máy được điều khiển, ở thiết bị đó bật "Vân tay thay mật khẩu". Rồi trên thiết bị, nhập mật khẩu một lần và chọn "Nhớ thiết bị này". Trình duyệt tạo một passkey, và từ đó bạn chỉ chọn máy rồi chạm cảm biến (hoặc dùng khuôn mặt hay khóa màn hình).

<img src="docs/images/14-remember.png" width="220" alt="Form mật khẩu đề nghị nhớ thiết bị">

Một passkey dùng được cho mọi máy của bạn, nhưng mỗi máy phải cho phép riêng và tự đếm 30 ngày từ lần cuối mật khẩu được gõ ở máy đó. "Ngắt", "Đăng xuất", đổi mật khẩu và tắt tính năng này đều chấm dứt nó ngay. Máy còn đòi khóa riêng của thiết bị, nên một passkey bị chép sang điện thoại khác tự nó không mở được gì.

Trang mà máy tự phát ở `https://<địa chỉ>:6868` không có passkey, vì passkey cần tên miền.

### Bạn được báo khi có người đang điều khiển

Khi một thiết bị nắm quyền điều khiển, các làn sóng trên biểu tượng PhoLink ở khay hệ thống nhấp nháy suốt thời gian đó, và một biểu ngữ màu vàng hiện ở góc trên bên trái màn hình máy được điều khiển. Biểu ngữ ghi tên và địa chỉ IP của thiết bị, có nút "Ngắt". Nó hiện ở mỗi lần kết nối, tự mất sau 15 giây hoặc khi bạn đóng, và hiện lại mỗi 15 phút. PhoLink tự vẽ nó, không phải thông báo của desktop, nên nó vẫn hiện khi thông báo bị tắt.

<img src="docs/images/11-warning.png" width="380" alt="Biểu ngữ trên máy được điều khiển">

Người đang điều khiển có chuột, nên họ cũng đóng được biểu ngữ. Biểu tượng vẫn tiếp tục nhấp nháy.

Biểu tượng ở khay phải đang chạy thì mới có biểu ngữ. Nếu bạn đóng nó, trên Linux agent gửi một thông báo desktop thường (qua `notify-send`, gói `libnotify-bin`), desktop có thể giấu thông báo ấy; trên Windows, và với dịch vụ hệ thống trên Linux, thì không có gì. Trên Wayland, desktop quyết định biểu ngữ nằm ở đâu. Màn hình khóa sẽ che nó.

### Trên điện thoại

Kéo một ngón để di chuột, chạm để bấm. Thanh ở dưới có bàn phím, chat và cài đặt hình. Nút ⋮ của nó chuyển giữa touchpad và chạm trực tiếp, và liệt kê các cử chỉ.

<img src="docs/images/6-phone.png" width="220" alt="Một máy được điều khiển từ điện thoại"> <img src="docs/images/7-phone-controls.png" width="220" alt="Các nút sau nút ⋮"> <img src="docs/images/8-phone-chat.png" width="220" alt="Chat trên điện thoại">

Các ảnh chụp từ một điện thoại giả lập và một máy ví dụ ([cách làm](docs/images/make/run.sh)).

### Terminal trong trình duyệt (Linux)

Một thiết bị có thể mở shell của máy được điều khiển dưới dạng văn bản, dễ dùng trên điện thoại hơn là nhìn hình một cửa sổ terminal. Mặc định nó tắt với mọi thiết bị.

1. Trên máy được điều khiển, mở PhoLink và tìm thiết bị trong danh sách. Ở mục "Terminal", chọn "Hỏi mỗi lần" hoặc "Luôn cho" và xác nhận. Bạn chỉ nới thêm quyền được khi không ai đang điều khiển. "Luôn cho" còn chạy cả khi không có ai ngồi ở máy, nên chỉ dùng cho thiết bị của chính bạn.

   <img src="docs/images/17-terminal-allow.png" width="300" alt="Thiết bị trong danh sách, với các lựa chọn terminal: tắt, hỏi mỗi lần và luôn cho">

2. Trên thiết bị kia, kết nối như thường và bấm nút terminal trên thanh.

   <img src="docs/images/18-terminal-button.png" width="300" alt="Thanh trên điện thoại, với vòng quanh nút terminal">

3. Nếu bạn chọn "Hỏi mỗi lần", máy được điều khiển sẽ hỏi. Bấm "Chấp nhận" ở đó bằng chuột trong vòng 30 giây. Với "Luôn cho" thì không hỏi gì.

   <img src="docs/images/20-terminal-waiting.png" width="220" alt="Điện thoại chờ terminal được cho phép"> <img src="docs/images/19-terminal-ask.png" width="300" alt="Cửa sổ hỏi có cho phép terminal không">

4. Gõ trong terminal. Hàng ở dưới có những phím điện thoại không có, và "Soạn" cho bạn viết cả đoạn rồi mới gửi. "Đóng" chỉ ẩn terminal; "Kết thúc" mới kết thúc shell.

   <img src="docs/images/12-terminal.png" width="220" alt="Terminal trên điện thoại"> <img src="docs/images/13-terminal-window.png" width="300" alt="Cửa sổ khi một terminal đang mở">

Đây là một shell bình thường của người dùng mà PhoLink chạy dưới quyền. Bạn chạy được chương trình nào cũng được trong đó. PhoLink không tự đọc hay gõ gì ở đó, và không biết bạn chạy gì.

Khi một terminal đang mở, cửa sổ báo như vậy và hiện nội dung trên đó, và bạn có thể đóng nó ngay ở đó. "Ngắt", xóa thiết bị, hết phiên và việc một thiết bị khác giành quyền đều kết thúc shell cùng những gì nó đã chạy. Sau khi mất kết nối, shell đợi hai phút. Phiên kết thúc sau 30 phút không có thao tác nhập, kể cả khi một chương trình trong terminal vẫn đang bận.

Với dịch vụ đóng gói sẵn, shell chạy trong một cgroup riêng, và đóng nó là giết hết mọi thứ trong đó cùng lúc, kể cả những gì đã chạy bằng `sudo`. Vì vậy đừng chạy một lần nâng cấp dài trong đó mà không có zellij hay tmux (xem dưới): mất kết nối sẽ cắt nó sau hai phút.

Chương trình chạy qua một dịch vụ như Docker hay `systemd-run`, hoặc đã chuyển sang cgroup khác, vẫn chạy tiếp sau khi shell đóng. Khi không có cgroup thì những chương trình chạy bằng root cũng vậy, cả những chương trình giấu môi trường của mình và rời khỏi session.

Terminal chỉ được đưa ra ở nơi shell đăng nhập của bạn có trong `/etc/shells`, và không bao giờ cho tài khoản `pholink-system`.

Một session zellij hoặc tmux được bắt đầu ở nơi khác cũng sống lâu hơn nó. Với việc dài, hãy tạo session trong một terminal ngay trên máy và nối vào nó từ đây (`zellij attach <tên>`): thứ chạy trong đó vẫn chạy khi điện thoại đã đi. Một session được tạo bên trong terminal này thì kết thúc cùng nó. Điều này cũng có nghĩa "Ngắt", xóa thiết bị và đổi mật khẩu không dừng được những gì đã gõ vào một session như vậy. Nếu nghi có người khác đã dùng, hãy kết thúc nó nữa (`zellij kill-session <tên>`, `tmux kill-session -t <tên>`).

### Thiết bị chỉ được xem

Khi một thiết bị xin ghép đôi, chọn "Cho phép, chỉ xem" trong cửa sổ, hoặc chạy `pholink pair --view`. Thiết bị đã ghép đôi rồi thì có "Chỉ cho xem" trong danh sách thiết bị; những gì nó đang mở sẽ kết thúc ngay.

Thiết bị như vậy thấy màn hình và chat được. Máy được điều khiển bỏ qua chuột và bàn phím của nó và không cho nó clipboard, âm thanh, terminal hay nút bật máy, và nó luôn đăng nhập bằng mật khẩu. Nó không giành quyền được từ thiết bị đang điều khiển, còn thiết bị đang điều khiển giành lại từ nó mà không cần hỏi. Mỗi lúc chỉ một thiết bị xem hoặc điều khiển, nên khi nó đang xem thì không ai khác vào được.

Để nó điều khiển lại, hãy xóa nó rồi ghép đôi mới. PhoLink cũ hơn 0.9.8 không biết loại thiết bị này và từ chối chúng, nên quay về bản cũ không làm chúng điều khiển được.

### Bật một máy đang tắt

Giả sử B đang tắt và A, một máy PhoLink khác trong cùng mạng, đang chạy. Trên A, mở PhoLink và bật "Bật giúp máy khác" trong Cài đặt (hoặc `pholink set wake-others on`). Đăng nhập vào B một lần khi nó đang chạy để trình duyệt biết các card mạng của nó, và vào A một lần để nó biết A bật được máy khác.

Sau đó, khi bạn chọn B trên [trang PhoLink](https://voidthrum.github.io/pholink/) mà nó không trả lời, trang đề nghị "Bật qua A". Bạn đăng nhập vào A, và A gửi tín hiệu Wake-on-LAN. Việc này không cho ai điều khiển A, nhưng cửa sổ của A hiện một thông báo và nhật ký của nó có thêm một dòng.

B cần bật Wake-on-LAN trong BIOS và card mạng, và thường phải dùng dây mạng. A chỉ lấy từ trình duyệt các địa chỉ phần cứng, và chỉ gửi tới những mạng riêng của chính các card mạng của nó. Hiện cả hai máy phải chạy Linux. Một lần thử thấy tín hiệu rời A; chưa ai bật được một máy thật bằng nó.

### Gửi file vào máy (Linux)

Bật "Được gửi file vào máy này" cho một thiết bị trong cửa sổ. Khi thiết bị đó đang điều khiển máy, "Gửi file" nằm trong menu ☰. Người ở máy thấy tên, kích thước và thiết bị, và chấp nhận từng file bằng chuột. Nếu không có ai ở đó thì không file nào vào. Trong lúc câu hỏi đang hiện, chuột và bàn phím từ xa không làm được gì.

File vào `Downloads/PhoLink` trong thư mục home, dưới tên của nó hoặc tên đó kèm một số. Chỉ người dùng đó đọc được, và nó không được mở. Một file tối đa 50 MB, một giờ nhận tối đa 20 file, và PhoLink để trống ít nhất 500 MB trên đĩa. File nào không đến đủ sẽ bị xóa.

Bằng cách này một thiết bị không liệt kê, đọc hay xóa được gì. `Downloads` phải là một thư mục thật trong thư mục home; link thì bị từ chối. Dịch vụ hệ thống không có tính năng nhận file.

### Nhật ký

"Nhật ký" trong cửa sổ, hoặc `pholink log`, liệt kê ai đã được ghép đôi, đăng nhập, điều khiển hoặc chỉ xem và trong bao lâu, những lần sai mật khẩu, terminal đã mở, file đã nhận, máy đã được bật, và các thay đổi về những gì một thiết bị được làm. Nhật ký giữ tối đa 90 ngày và chỉ đọc được trên chính máy đó. Những gì đã gõ, chat, copy hay chạy trong terminal không có trong đó.

Ai điều khiển máy thì sửa được các file này, nên chúng cho bạn biết chuyện đã xảy ra nhưng không chứng minh được gì.

### Màn hình đen

Máy đã tắt màn hình thường cho hình đen, hoặc không có hình, cho tới khi ai đó nhấn một phím ở đó và hình được lấy lại. "Làm sáng màn hình", ở đầu menu "Gửi phím" và được đề nghị khi hình đen, làm cả hai việc: nó nhấn Shift, dịch con trỏ một pixel, và lấy lại hình mà không tải lại trang. Nó thử ba lần. Bạn cũng có thể gửi một phím bất kỳ từ menu rồi nhấn F5.

Nó không mở khóa máy, và không đánh thức được máy đang ngủ.

<img src="docs/images/15-wake.png" width="220" alt="Hình đen, với nút làm sáng màn hình"> <img src="docs/images/16-keys.png" width="220" alt="Menu gửi phím">

### Gửi phím

Menu "Gửi phím" có những phím và tổ hợp mà trình duyệt giữ cho mình hoặc điện thoại không có, như Ctrl+Alt+Del, Alt+Tab, phím Windows, F1 đến F12 và các console Linux. Bạn có thể tự ghép và lưu trong trình duyệt. Những tổ hợp đóng hoặc khóa thứ gì đó sẽ đòi nhấn lần thứ hai. Trên Windows, Ctrl+Alt+Del từ đây không tới được màn hình bảo mật.

### Nếu có gì không chạy

Nếu địa chỉ của máy đổi, bấm "Copy" bên cạnh "Copy link địa chỉ mới" trong cửa sổ của nó và mở link đó trong trình duyệt đã ghép đôi.

Nếu link không chạy trong trình duyệt của bạn, bấm "Cách khác" trong cửa sổ. Khi đó bạn dùng một trang mà máy A tự phát ở `https://<địa chỉ>:6868`, và so sánh chứng chỉ của nó một lần.

| Trình duyệt | Qua link |
|---|---|
| Chrome | chạy (đã thử: 156 trên Linux) |
| Firefox | không chạy (đã thử: 158); dùng "Cách khác" |
| Chrome trên Android | kết nối được (đã thử qua Tailscale); các nút điều khiển chỉ được kiểm trên một điện thoại giả lập |
| Edge, Safari, các trình duyệt khác trên điện thoại | chưa thử |

Khi ở ngoài nhà, cài [Tailscale](https://tailscale.com/) trên cả hai thiết bị và đăng nhập cùng một tài khoản. Bật nó trước khi kết nối. Nếu máy không có địa chỉ Tailscale, cửa sổ và `pholink status` báo rằng chỉ những máy cùng mạng với nó kết nối được. Nếu một máy chỉ có địa chỉ Tailscale, trang bảo bạn bật Tailscale cả trên thiết bị này trước khi kết nối. VPN khác cũng dùng được, nhưng PhoLink không phân biệt nó với một mạng thường, nên khi đó hãy bỏ qua cảnh báo.

PhoLink dùng TCP 6868 và UDP 6868-6888. Nếu ufw đang bật, cửa sổ đề nghị mở chúng, hoặc chạy `sudo ufw allow pholink`. Trên Windows, bộ cài chỉ mở chúng cho mạng riêng tư và mạng miền, nên Wi-Fi được đặt là "Public" vẫn đóng.

| Lệnh | Làm gì |
|---|---|
| `pholink pair` | thêm thiết bị bằng link (`--code`, `--link`: cho trang mà máy tự phát) |
| `pholink devices`, `revoke <id>` | liệt kê, xóa thiết bị |
| `pholink address` | link báo địa chỉ mới cho trình duyệt đã ghép đôi |
| `pholink password [--random]` | đổi mật khẩu, đăng xuất mọi thiết bị |
| `pholink status` | địa chỉ và trạng thái |
| `pholink set clipboard on` | chia sẻ clipboard (mặc định tắt) |

Trang và cửa sổ có tiếng Anh và tiếng Việt, theo ngôn ngữ của trình duyệt và hệ thống.

## Cách hoạt động

```mermaid
flowchart LR
    subgraph B["Máy B: điều khiển"]
        BR["Trình duyệt<br/>(không cài gì)"]
    end
    subgraph A["Máy A: được điều khiển, chạy PhoLink"]
        WEB["Ghép đôi và đăng nhập<br/>cổng 6868"]
        CORE["Chụp màn hình, mã hóa bằng GPU,<br/>chuột và bàn phím"]
        WIN["Cửa sổ trên máy:<br/>thêm, duyệt, ngắt"]
        WEB --- CORE
        WIN -- "kênh cục bộ" --- WEB
    end
    PAGE["voidthrum.github.io/pholink<br/>(trang tĩnh, GitHub Pages)"] -- "HTTPS: chỉ riêng trang" --> BR
    BR -- "WebTransport UDP 6868, hoặc HTTPS TCP 6868" --> WEB
    BR <-- "WebRTC: hình, tiếng, chuột, bàn phím<br/>UDP 6869-6888" --> CORE
```

Hình và thao tác nhập đi thẳng giữa hai máy.

### Thêm một thiết bị (một lần cho mỗi trình duyệt)

```mermaid
sequenceDiagram
    actor P as Người ở máy A
    participant A as PhoLink (A)
    participant B as Trình duyệt (B)
    P->>A: Cho máy khác điều khiển
    A-->>P: Link dùng một lần, đã copy
    P->>B: Gửi link và mở nó
    Note over B: Trang từ voidthrum.github.io/pholink. Phần sau # trong link ở lại trong trình duyệt:<br/>địa chỉ của A, dấu vân tay chứng chỉ của nó, một bí mật
    B->>A: Kết nối trực tiếp (WebTransport). Chính trình duyệt từ chối mọi chứng chỉ khác
    B->>B: Tạo một khóa không thể rời trình duyệt
    B->>A: Bí mật từ link + khóa công khai
    A-->>P: 6 chữ số
    B-->>P: 6 chữ số
    P->>A: Cho phép, nếu giống nhau
    Note over A,B: Đã đăng nhập
```

GitHub phát trang. Sau đó trình duyệt kết nối tới máy A qua LAN hoặc VPN; GitHub không thấy bí mật trong link, mật khẩu hay phiên.

### Trang voidthrum.github.io/pholink làm gì

Trang là bộ xem: nó hiện màn hình máy A trong trình duyệt của bạn và gửi chuột, phím của bạn tới đó. Nó là các file trong [agent/src/web/page](agent/src/web/page), được đăng bởi [workflow này](.github/workflows/pages.yml), và không có máy chủ riêng.

Nó không bao giờ đòi tài khoản Google, GitHub hay Microsoft. Mật khẩu duy nhất nó hỏi là mật khẩu PhoLink đã đặt trên máy A. Mật khẩu đó chỉ gửi tới máy A, và trang không lưu nó (trình duyệt của bạn có thể đề nghị lưu). Nó không có quảng cáo hay công cụ theo dõi.

Trình duyệt giữ tên và địa chỉ các máy bạn đã thêm, cùng một khóa cho mỗi máy. Khóa không xuất ra được. GitHub thấy địa chỉ IP của bạn khi trang tải, như mọi website.

Trước khi gõ mật khẩu, hãy kiểm tra địa chỉ đúng là `voidthrum.github.io/pholink`. Nếu bạn không muốn dùng trang ở GitHub, bấm "Cách khác" trong cửa sổ: máy A khi đó tự phát chính trang ấy.

### Những lần sau

```mermaid
sequenceDiagram
    participant B as Trình duyệt đã ghép đôi
    participant A as Máy A
    B->>A: Mở voidthrum.github.io/pholink, chọn máy: kết nối trực tiếp
    A-->>B: Nonce dùng một lần
    B->>A: Chữ ký bằng khóa của thiết bị + mật khẩu
    A->>A: Kiểm tra chữ ký, rồi mật khẩu (Argon2id)
    A-->>B: Phiên (30 phút không dùng, tối đa 12 giờ)
    B->>A: Xin quyền điều khiển
    A-->>B: Hình và tiếng
    B->>A: Chuột và bàn phím
```

Mỗi lúc chỉ một thiết bị điều khiển máy. Nếu thiết bị thứ hai thử, người ở máy A được hỏi. Xóa một thiết bị hoặc đổi mật khẩu thì phiên của nó kết thúc ngay.

## Bảo mật

Để vào được, một thiết bị phải được duyệt ngay tại máy, và người đó phải biết mật khẩu. Có hai ngoại lệ: lần đăng nhập đầu sau khi ghép đôi bằng link không hỏi mật khẩu, và thiết bị bạn cho phép dùng passkey thì dùng nó trong 30 ngày.

PhoLink chỉ nhận kết nối từ địa chỉ LAN và VPN và mã hóa tất cả. Đừng mở các cổng của nó ra Internet.

Ai có một link chưa dùng thì xin được vào trong mười phút. Chỉ gửi nó cho thiết bị của chính bạn, và chỉ bấm "Cho phép" khi cả hai màn hình hiện cùng sáu chữ số.

Link mở một trang trên GitHub Pages. Ai chiếm được GitHub hoặc tài khoản sở hữu repo này thì sửa được trang đó và lạm dụng phiên của người mở nó. "Cách khác" tránh được GitHub.

Cả các chữ số lẫn mọi thứ trình duyệt ký về sau đều dựa trên một lần ghép đôi: các chứng chỉ trong link, khóa của trình duyệt, và một số ngẫu nhiên từ mỗi bên, trong đó máy cam kết số của mình trước. Ai đổi được link trên đường đi chỉ có một phần triệu cơ hội đoán trúng. Thiết bị được ghép trước 0.9.6 không có điều này. Hãy ghép lại chúng: link cũ có thể bị chuyển tiếp, và cả hai màn hình vẫn hiện cùng các chữ số.

Passkey không bảo vệ trước một trang bị đổi: trang đó có thể đợi tới khi bạn chạm cảm biến rồi dùng phiên của bạn, hoặc đăng ký một khóa của riêng nó thay cho khóa của bạn khi bạn gõ mật khẩu. Nó chỉ chặn người có thiết bị của bạn nhưng không có ngón tay hay khóa màn hình của bạn.

Phiên của trang trên GitHub thuộc về khóa của trình duyệt. Chỉ token của nó, lấy ra khỏi trang, không mở được gì.

Trên Wayland, desktop hỏi người ở máy trước khi màn hình được chia sẻ. Một dịch vụ root tránh câu hỏi đó đi kèm gói và đang tắt; [trang của nó](docs/linux-capture-service.md) nói cách bật, và việc nó cho các chương trình khác của cùng người dùng làm. X11 không cần nó.

Trang mà máy A tự phát có chứng chỉ tự ký, nên trình duyệt cảnh báo bạn lần đầu. Bạn so dấu vân tay trước khi tạo link. Nếu sau này trình duyệt cảnh báo lại, hãy dừng, và đừng gõ mật khẩu.

Một số điều khác cần biết:

- Terminal đặt ở "Luôn cho" cho thiết bị đó chạy mọi lệnh với quyền của người dùng trên máy. Khi đó chỉ cần trộm thiết bị và biết mật khẩu là đủ.
- Ai đang điều khiển làm được mọi việc người ngồi ở máy làm được, kể cả thêm thiết bị.
- Trên Windows, dịch vụ chạy dưới quyền SYSTEM cũng phục vụ cổng. Việc tách hai phần chưa làm.
- PhoLink không tự cập nhật. Chưa có khóa ký bản phát hành.

Thiết kế được mô tả, bằng tiếng Việt, trong [`docs/superpowers/specs`](docs/superpowers/specs/2026-11-30-pholink-easy-design.md).

Để báo một lỗ hổng bảo mật, xem [SECURITY.md](SECURITY.md).

## Build

Trên Linux, chạy `scripts/packaging/linux/build-packages.sh <thư mục đầu ra>` trong một container `ubuntu:24.04`. Trên Windows, chạy workflow Build bằng tay. [`pholink-build-test`](.claude/skills/pholink-build-test/SKILL.md) có chi tiết.

## Nguồn gốc và ghi công

| | |
|---|---|
| Dự án gốc | [Lunaris](https://github.com/collyn/lunaris) |
| Tác giả gốc | Nguyen Tien Huy ([@collyn](https://github.com/collyn)) |
| Chụp và mã hóa hình | [lunaris-media](https://github.com/collyn/lunaris-media), cùng tác giả, bản `1dc3e66` (GPL-3.0-or-later), để trong [media](media) kèm các bản vá bảo mật ([đã sửa gì](media/PHOLINK.md)) |
| Fork từ | Lunaris 0.8.10, commit [`6f588f2`](https://github.com/collyn/lunaris/commit/6f588f20d3977396477e33369c940fcff698a624), sửa đổi từ 2026-11-29 |
| Người fork | [VoidThrum](https://github.com/VoidThrum), với sự giúp của một trợ lý AI |
| Giấy phép | GPL-3.0-or-later, giấy phép của Lunaris 0.8.10: [LICENSE](LICENSE). Không có gì từ các bản sau, theo giấy phép AGPL, trong này |
| Bản quyền | Lunaris và lunaris-media: © 2026 Nguyen Tien Huy. Các thay đổi và phần thêm của PhoLink: © 2026 VoidThrum |

Repo giữ nguyên lịch sử commit của tác giả gốc. Lỗi của PhoLink hãy báo ở đây, đừng gửi cho tác giả gốc.

Cảm ơn Nguyen Tien Huy, và các dự án mà Lunaris dựa vào: [RustDesk](https://rustdesk.com/), [Sunshine](https://github.com/LizardByte/Sunshine), [Moonlight](https://moonlight-stream.org/). [THIRD-PARTY-NOTICES](scripts/packaging/THIRD-PARTY-NOTICES.md) liệt kê các thành phần đi kèm và mã được port.
