# Shelly Desktop App

Giao diện Desktop cho trình quản lý SSH Shelly (Tauri + React).

## 🚀 Chạy ứng dụng

Trong thư mục `apps/desktop`, chạy các lệnh sau:

### 1. Cài đặt thư viện (nếu chưa làm)
```bash
npm install
```

### 2. Chạy chế độ phát triển (Tauri Dev)
```bash
npm run tauri dev
```

> [!NOTE]
> Lần đầu tiên chạy lệnh `tauri dev` sẽ mất vài phút để Rust biên dịch toàn bộ mã nguồn sang mã máy. Các lần chạy sau sẽ có cơ chế cache giúp tốc độ khởi động nhanh hơn.

## 📁 Cấu trúc thư mục

- `src/`: Mã nguồn giao diện (React + TypeScript).
- `src-tauri/`: Mã nguồn Backend (Rust) xử lý SSH, SFTP.
- `src/components/`: Chứa các UI components như TerminalTab, HostEditor, v.v.
- `src/stores/`: Quản lý trạng thái ứng dụng (Zustand).
