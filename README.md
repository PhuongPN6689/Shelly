# Shelly SSH Client

Shelly là một ứng dụng SSH và SFTP hiệu suất cao, đa nền tảng (Desktop & Mobile), được xây dựng với ưu tiên hàng đầu về bảo mật, tốc độ và trải nghiệm người dùng tối ưu.

## 🚀 Tính năng chính

### 1. Terminal split-view mạnh mẽ
- Hỗ trợ chia màn hình tối đa **16 cửa sổ** đồng thời.
- Tính năng **Command Broadcasting**: Gửi lệnh đến tất cả các tab đang mở cùng lúc.
- Hiệu suất render cực nhanh dựa trên xterm.js và Rust core.

### 2. Đồng bộ hóa nâng cao (Advanced Sync)
- **Đa phương thức**: Đồng bộ qua Cloud (Shelly Backend), Git, hoặc File cục bộ.
- **Xử lý xung đột thông minh**: Sử dụng Lamport Timestamps và Content Hashes để phát hiện thay đổi đồng thời.
- **Manual Merge**: Giao diện giải quyết xung đột trực quan (Side-by-side diff).

### 3. Chia sẻ nhóm bảo mật (E2EE Team Sharing)
- Mô hình **Zero-Knowledge**: Dữ liệu được mã hóa đầu cuối (E2EE) bằng X25519 và AES-256-GCM.
- Máy chủ backend không bao giờ nhìn thấy thông tin đăng nhập thô.
- Chia sẻ quyền truy cập host cho thành viên trong team nhưng vẫn giữ quyền kiểm soát khóa cá nhân.

### 4. Tích hợp Vault (Bitwarden & 1Password)
- Kết nối trực tiếp với các trình quản lý mật khẩu hàng đầu qua CLI.
- **Không lưu trữ mật khẩu master**: Shelly chỉ tiêu thụ dữ liệu tạm thời từ CLI chính thức, đảm bảo an toàn tuyệt đối.

### 5. Multi-Server SFTP Transfer
- Sao chép file trực tiếp giữa **hai server từ xa** mà không cần tải về máy cục bộ.
- Sử dụng cơ chế **Streaming Pipeline** (Piping) để đạt tốc độ tối đa và tiết kiệm băng thông.

## 🏗️ Kiến trúc hệ thống

- **Core Engine**: Viết bằng **Rust** (sử dụng thư viện `russh` bất đồng bộ).
- **Desktop App**: Sử dụng **Tauri** + **React** + **TypeScript**.
- **Mobile App**: Sử dụng **Flutter** (kết nối với Rust core qua FFI).
- **Backend Service**: Viết bằng **Axum** (Rust) + **PostgreSQL**.
- **Security**: Tuân thủ tiêu chuẩn AES-256-GCM cho dữ liệu tĩnh và ECIES cho chia sẻ nhóm.

## 🛠️ Hướng dẫn phát triển

### 1. Chuẩn bị môi trường
- Cài đặt **Rust** (1.75+).
- Cài đặt **Node.js** và **npm**.
- Cài đặt **Docker** (để chạy backend và database).

### 2. Chạy Backend (Sync Service)
```bash
cd backend
docker-compose up -d
```

### 3. Build Core & Desktop
```bash
# Build Rust core
cd core
cargo build

# Chạy ứng dụng Desktop (Tauri)
cd apps/desktop
npm install
npm run tauri dev
```

## 📜 Hiến chương dự án (Constitution)

Dự án Shelly tuân thủ nghiêm ngặt các nguyên tắc trong `constitution.md`:
1. **Chất lượng là trọng tâm**: Luôn ưu tiên độ ổn định và hiệu suất.
2. **Bảo mật mặc định**: Mã hóa là bắt buộc cho mọi dữ liệu nhạy cảm.
3. **Trải nghiệm người dùng mượt mà**: UI/UX phải đạt tiêu chuẩn cao cấp nhất.

---
© 2026 Shelly Project. Developed with obsession for performance and security.
