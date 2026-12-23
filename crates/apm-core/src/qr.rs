use qrcode::{Color, QrCode};

use crate::error::{ApmError, Result};

/// 行主布尔二维码矩阵（“true”=暗模块，无安静区）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrMatrix {
    pub width: usize,
    pub modules: Vec<bool>,
}

impl QrMatrix {
    /// 返回“（x，y）”处的模块是否为暗模块。
    pub fn is_dark(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.width {
            return false;
        }
        self.modules[y * self.width + x]
    }
}

/// 将任意UTF-8数据（例如Bilibili QR登录URL）编码到QR矩阵中。
pub fn encode_qr(data: &str) -> Result<QrMatrix> {
    let code = QrCode::new(data.as_bytes())
        .map_err(|err| ApmError::Other(format!("生成二维码失败：{err}")))?;
    let width = code.width();
    let modules = code
        .into_colors()
        .into_iter()
        .map(|c| c == Color::Dark)
        .collect();
    Ok(QrMatrix { width, modules })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_bilibili_login_url_with_finder_patterns() {
        let url = "https://passport.bilibili.com/h5-app/passport/login/scan?navhide=1&qrcode_key=0123456789abcdef0123456789abcdef&from=";
        let qr = encode_qr(url).unwrap();
        assert!(qr.width >= 21);
        assert_eq!(qr.modules.len(), qr.width * qr.width);

        // Top-left, top-right, and bottom-left finder corners must be dark.
        assert!(qr.is_dark(0, 0));
        assert!(qr.is_dark(qr.width - 1, 0));
        assert!(qr.is_dark(0, qr.width - 1));
    }
}
