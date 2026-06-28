use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn capture() -> Vec<u8> {
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return Vec::new();
        }

        let sdc = GetDC(0);
        let mdc = CreateCompatibleDC(sdc);
        let bmp = CreateCompatibleBitmap(sdc, w, h);
        let old = SelectObject(mdc, bmp);
        BitBlt(mdc, 0, 0, w, h, sdc, 0, 0, SRCCOPY);
        SelectObject(mdc, old);

        let row = ((w * 3 + 3) / 4) * 4;
        let img_sz = (row * h) as u32;
        let file_sz = 54 + img_sz;

        let mut data = vec![0u8; file_sz as usize];
        data[0] = b'B';
        data[1] = b'M';
        data[2..6].copy_from_slice(&file_sz.to_le_bytes());
        data[10..14].copy_from_slice(&54u32.to_le_bytes());
        data[14..18].copy_from_slice(&40u32.to_le_bytes());
        data[18..22].copy_from_slice(&(w as u32).to_le_bytes());
        data[22..26].copy_from_slice(&(h as u32).to_le_bytes());
        data[26..28].copy_from_slice(&1u16.to_le_bytes());
        data[28..30].copy_from_slice(&24u16.to_le_bytes());
        data[34..38].copy_from_slice(&img_sz.to_le_bytes());

        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader.biSize =
            std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = h;
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 24;
        bmi.bmiHeader.biCompression = 0;

        GetDIBits(
            mdc,
            bmp,
            0,
            h as u32,
            data[54..].as_mut_ptr() as _,
            &mut bmi,
            0,
        );

        DeleteObject(bmp);
        DeleteDC(mdc);
        ReleaseDC(0, sdc);
        data
    }
}
