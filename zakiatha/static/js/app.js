// static/js/app.js
// Progressive enhancement & API bridge for ZakiTopup Rust SSR application.
// All auth, pricing, voucher validation, and database operations execute strictly on the Rust server.

const formatRupiah = (amount) =>
    new Intl.NumberFormat('id-ID', {
        style: 'currency',
        currency: 'IDR',
        minimumFractionDigits: 0,
        maximumFractionDigits: 0,
    }).format(Math.round(amount || 0));

const escapeHtml = (str) =>
    String(str ?? '')
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#39;');

const refreshIcons = () => {
    if (window.lucide) {
        window.lucide.createIcons();
    }
};

function showToast(message, type = 'success') {
    const container = document.getElementById('toast-container');
    if (!container) return;
    const toast = document.createElement('div');
    toast.className = `toast-notification ${type}`;
    const iconName = type === 'error' ? 'alert-circle' : 'check-circle';
    toast.innerHTML = `<i data-lucide="${iconName}" style="width:18px;height:18px;"></i><span>${escapeHtml(message)}</span>`;
    container.appendChild(toast);
    refreshIcons();
    setTimeout(() => {
        toast.style.opacity = '0';
        toast.style.transform = 'translateY(-10px)';
        toast.style.transition = 'all 0.3s ease';
        setTimeout(() => toast.remove(), 300);
    }, 3200);
}

async function apiRequest(url, options = {}) {
    const res = await fetch(url, {
        headers: {
            'Content-Type': 'application/json',
            ...(options.headers || {}),
        },
        credentials: 'same-origin',
        ...options,
    });
    const data = await res.json().catch(() => ({ success: false, message: 'Respons server tidak valid.' }));
    if (!res.ok || data.success === false) {
        throw new Error(data.message || `Permintaan gagal (${res.status})`);
    }
    return data;
}

// ============================================================================
// GLOBAL NAVIGATION & THEME
// ============================================================================

function initGlobalShell() {
    // Theme persistence
    const savedTheme = localStorage.getItem('topup_store_theme');
    if (savedTheme === 'light') {
        document.documentElement.classList.add('light-theme');
    }

    const syncThemeIcon = () => {
        const isLight = document.documentElement.classList.contains('light-theme');
        const navIcon = document.getElementById('nav-theme-icon');
        if (navIcon) {
            navIcon.setAttribute('data-lucide', isLight ? 'moon' : 'sun');
        }
        refreshIcons();
    };

    document.querySelectorAll('.theme-toggle-btn').forEach((btn) => {
        btn.addEventListener('click', () => {
            const isLight = document.documentElement.classList.toggle('light-theme');
            localStorage.setItem('topup_store_theme', isLight ? 'light' : 'dark');
            syncThemeIcon();
        });
    });
    syncThemeIcon();

    // Mobile drawer
    const hamburgerBtn = document.getElementById('hamburger-btn');
    const navLinks = document.getElementById('main-nav-links');
    const overlay = document.getElementById('mobile-nav-overlay');
    const toggleDrawer = (open) => {
        if (!hamburgerBtn || !navLinks) return;
        hamburgerBtn.classList.toggle('active', open);
        hamburgerBtn.setAttribute('aria-expanded', open ? 'true' : 'false');
        navLinks.classList.toggle('open', open);
        if (overlay) overlay.classList.toggle('active', open);
        document.body.style.overflow = open ? 'hidden' : '';
    };

    if (hamburgerBtn) {
        hamburgerBtn.addEventListener('click', () => {
            toggleDrawer(!navLinks.classList.contains('open'));
        });
    }
    if (overlay) {
        overlay.addEventListener('click', () => toggleDrawer(false));
    }
    if (navLinks) {
        navLinks.querySelectorAll('a').forEach((a) => {
            a.addEventListener('click', () => toggleDrawer(false));
        });
    }
}

// ============================================================================
// HOME PAGE (CAROUSEL, SLIDERS, LIVE SEARCH & CATEGORY TABS)
// ============================================================================

function initHomePage() {
    const track = document.getElementById('hero-carousel-track');
    const slides = document.querySelectorAll('.hero-slide');
    const dots = document.querySelectorAll('.hero-dot');
    const prevBtn = document.getElementById('hero-prev');
    const nextBtn = document.getElementById('hero-next');

    if (track && slides.length > 0) {
        let idx = 0;
        let timer = null;
        const goTo = (n) => {
            idx = (n + slides.length) % slides.length;
            track.style.transform = `translateX(-${idx * 100}%)`;
            dots.forEach((d, i) => d.classList.toggle('active', i === idx));
        };
        const start = () => {
            clearInterval(timer);
            timer = setInterval(() => goTo(idx + 1), 5000);
        };
        prevBtn?.addEventListener('click', (e) => {
            e.preventDefault();
            goTo(idx - 1);
            start();
        });
        nextBtn?.addEventListener('click', (e) => {
            e.preventDefault();
            goTo(idx + 1);
            start();
        });
        dots.forEach((dot) => {
            dot.addEventListener('click', () => {
                goTo(Number(dot.dataset.index || 0));
                start();
            });
        });
        track.addEventListener('mouseenter', () => clearInterval(timer));
        track.addEventListener('mouseleave', start);
        start();
    }

    // Horizontal game grid sliders
    document.querySelectorAll('.game-grid-container').forEach((container) => {
        const grid = container.querySelector('.game-grid');
        const btnPrev = container.querySelector('.slide-arrow.prev');
        const btnNext = container.querySelector('.slide-arrow.next');
        if (!grid || !btnPrev || !btnNext) return;

        const syncButtons = () => {
            const maxScroll = grid.scrollWidth - grid.clientWidth;
            btnPrev.classList.toggle('disabled', grid.scrollLeft <= 5);
            btnNext.classList.toggle('disabled', grid.scrollLeft >= maxScroll - 5);
        };

        btnPrev.addEventListener('click', () => {
            const w = grid.querySelector('.game-card-wrapper')?.clientWidth || 220;
            grid.scrollBy({ left: -w, behavior: 'smooth' });
        });
        btnNext.addEventListener('click', () => {
            const w = grid.querySelector('.game-card-wrapper')?.clientWidth || 220;
            grid.scrollBy({ left: w, behavior: 'smooth' });
        });
        grid.addEventListener('scroll', syncButtons);
        syncButtons();
    });

    // Category filter & search
    const searchInput = document.getElementById('game-search');
    const tabBtns = document.querySelectorAll('.tab-btn');
    const sections = document.querySelectorAll('.category-section');
    const noGames = document.getElementById('no-games-found');
    let activeCategory = 'all';

    const applyFilter = () => {
        const q = (searchInput?.value || '').trim().toLowerCase();
        let totalVisible = 0;

        sections.forEach((sec) => {
            const groupCat = sec.dataset.groupCategory;
            const catMatch = activeCategory === 'all' || activeCategory === groupCat;
            if (!catMatch) {
                sec.style.display = 'none';
                return;
            }
            let visibleInGroup = 0;
            sec.querySelectorAll('.game-card-wrapper').forEach((card) => {
                const name = card.dataset.gameName || '';
                const show = !q || name.includes(q);
                card.style.display = show ? '' : 'none';
                if (show) visibleInGroup++;
            });
            sec.style.display = visibleInGroup > 0 ? '' : 'none';
            totalVisible += visibleInGroup;
        });

        if (noGames) {
            noGames.style.display = totalVisible === 0 ? 'block' : 'none';
        }
    };

    searchInput?.addEventListener('input', applyFilter);
    tabBtns.forEach((btn) => {
        btn.addEventListener('click', () => {
            tabBtns.forEach((b) => b.classList.remove('active'));
            btn.classList.add('active');
            activeCategory = btn.dataset.category || 'all';
            applyFilter();
        });
    });
}

// ============================================================================
// DETAIL PAGE (4-STEP CHECKOUT WIZARD)
// ============================================================================

function initDetailPage() {
    const root = document.getElementById('detail-page-root');
    if (!root) return;

    const data = JSON.parse(root.dataset.bootstrap || '{}');
    const game = data.game;
    const products = data.products || [];
    const paymentMethods = data.paymentMethods || [];
    const userPoints = Number(data.userPoints || 0);

    let selectedProduct = null;
    let selectedPayment = null;
    let usePoints = false;
    let activeVoucher = null;

    const paymentsContainer = document.getElementById('payment-methods-container');
    const pointsContainer = document.getElementById('points-usage-container');
    const togglePoints = document.getElementById('toggle-use-points');
    const summaryContainer = document.getElementById('checkout-summary-container');
    const voucherInput = document.getElementById('detail-voucher-input');
    const voucherBtn = document.getElementById('btn-apply-voucher');
    const voucherMsg = document.getElementById('detail-voucher-message');
    const whatsappInput = document.getElementById('customer-whatsapp');
    const submitBtn = document.getElementById('btn-submit-order');

    const checkoutModal = document.getElementById('checkout-modal');
    const modalTable = document.getElementById('checkout-details-table');
    const modalConfirm = document.getElementById('btn-modal-confirm');
    const warningModal = document.getElementById('warning-modal');
    const warningTitle = document.getElementById('warning-modal-title');
    const warningMsg = document.getElementById('warning-modal-message');

    const openWarning = (title, message) => {
        if (warningTitle) warningTitle.textContent = title;
        if (warningMsg) warningMsg.textContent = message;
        warningModal?.classList.add('active');
    };

    document.getElementById('btn-show-id-guide')?.addEventListener('click', () => {
        openWarning('Petunjuk User ID', document.querySelector('.help-box-content')?.textContent || '');
    });
    document.getElementById('btn-warning-ok')?.addEventListener('click', () => {
        warningModal?.classList.remove('active');
    });
    warningModal?.addEventListener('click', (e) => {
        if (e.target === warningModal) warningModal.classList.remove('active');
    });

    const calcFee = (prod, pm) => {
        if (!prod || !pm) return 0;
        if (pm.fee_type === 'percent') {
            return Math.round(prod.price * (pm.fee_value / 100));
        }
        return Math.round(pm.fee_value);
    };

    const calcPricing = () => {
        if (!selectedProduct || !selectedPayment) return null;
        const base = selectedProduct.price;
        const fee = calcFee(selectedProduct, selectedPayment);
        const subtotal = base + fee;
        let discount = 0;
        if (activeVoucher) {
            discount =
                activeVoucher.type === 'percent'
                    ? Math.round(subtotal * (activeVoucher.value / 100))
                    : Math.min(activeVoucher.value, subtotal);
        }
        const afterVoucher = Math.max(0, subtotal - discount);
        const ptsUsed = usePoints ? Math.min(userPoints, afterVoucher) : 0;
        const total = Math.max(0, afterVoucher - ptsUsed);
        return { base, fee, discount, ptsUsed, total };
    };

    const updateWizard = () => {
        const inputs = [...document.querySelectorAll('.game-input')];
        const step1Ok = inputs.every((el) => el.value.trim().length > 0);
        document.getElementById('wizard-step-1')?.classList.toggle('completed', step1Ok);
        document.getElementById('wizard-step-2')?.classList.toggle('active', step1Ok);
        document.getElementById('wizard-step-2')?.classList.toggle('completed', !!selectedProduct);
        document.getElementById('wizard-step-3')?.classList.toggle('active', !!selectedProduct);
        document.getElementById('wizard-step-3')?.classList.toggle('completed', !!selectedPayment);
        document.getElementById('wizard-step-4')?.classList.toggle('active', !!selectedPayment);
    };

    const updateSummary = () => {
        if (!summaryContainer) return;
        const pricing = calcPricing();
        if (!pricing) {
            summaryContainer.style.display = 'none';
            return;
        }
        summaryContainer.style.display = 'flex';
        summaryContainer.innerHTML = `
            <div style="font-weight:700;font-size:14px;border-bottom:1px solid var(--border-color);padding-bottom:6px;color:var(--text-primary);display:flex;align-items:center;gap:6px;">
                <i data-lucide="receipt" style="width:16px;height:16px;color:var(--primary);"></i>
                <span>Detail Rincian Pembayaran</span>
            </div>
            <div style="display:flex;justify-content:space-between;font-size:13px;color:var(--text-secondary);">
                <span>Produk:</span><span style="font-weight:600;color:var(--text-primary);">${escapeHtml(selectedProduct.name)}</span>
            </div>
            <div style="display:flex;justify-content:space-between;font-size:13px;color:var(--text-secondary);">
                <span>Harga:</span><span>${formatRupiah(pricing.base)}</span>
            </div>
            <div style="display:flex;justify-content:space-between;font-size:13px;color:var(--text-secondary);">
                <span>Biaya Admin:</span><span>${formatRupiah(pricing.fee)}</span>
            </div>
            ${pricing.discount > 0 ? `<div style="display:flex;justify-content:space-between;font-size:13px;color:var(--success);font-weight:600;"><span>Diskon Voucher (${escapeHtml(activeVoucher.code)}):</span><span>- ${formatRupiah(pricing.discount)}</span></div>` : ''}
            ${pricing.ptsUsed > 0 ? `<div style="display:flex;justify-content:space-between;font-size:13px;color:var(--success);font-weight:600;"><span>Potongan Poin:</span><span>- ${formatRupiah(pricing.ptsUsed)}</span></div>` : ''}
            <div style="display:flex;justify-content:space-between;font-size:13px;color:var(--text-secondary);">
                <span>Metode Pembayaran:</span><span style="font-weight:600;color:var(--secondary);">${escapeHtml(selectedPayment.name)}</span>
            </div>
            <div style="display:flex;justify-content:space-between;font-size:14px;font-weight:800;border-top:1px solid var(--border-color);padding-top:8px;color:var(--text-primary);margin-top:4px;">
                <span>Total Tagihan:</span><span style="color:var(--secondary);font-size:16px;">${formatRupiah(pricing.total)}</span>
            </div>
        `;
        refreshIcons();
    };

    const renderPayments = () => {
        if (!selectedProduct || !paymentsContainer) return;
        if (pointsContainer && userPoints > 0) {
            pointsContainer.style.display = 'block';
        }

        const groups = {
            ewallet: { name: 'E-Wallet & QRIS (Instan 24 Jam)', items: [] },
            va: { name: 'Virtual Account (Transfer Otomatis)', items: [] },
            retail: { name: 'Gerai Retail (Alfamart / Indomaret)', items: [] },
        };

        paymentMethods.forEach((pm) => {
            const key = pm.type === 'qris' ? 'ewallet' : pm.type;
            if (groups[key]) groups[key].items.push(pm);
        });

        let html = '<div class="payment-accordion">';
        Object.values(groups).forEach((group) => {
            if (group.items.length === 0) return;
            html += `<div class="payment-group-header"><span>${group.name}</span></div><div class="payment-group-content">`;
            group.items.forEach((pm) => {
                const fee = calcFee(selectedProduct, pm);
                const subtotal = selectedProduct.price + fee;
                const pts = usePoints ? Math.min(userPoints, subtotal) : 0;
                const finalPrice = Math.max(0, subtotal - pts);
                const isSelected = selectedPayment && selectedPayment.id === pm.id;
                html += `
                    <div class="payment-card payment-item ${isSelected ? 'selected' : ''}" data-pm-id="${escapeHtml(pm.id)}">
                        <div class="payment-left">
                            <div class="payment-logo-wrapper"><span class="payment-logo-text">${escapeHtml(pm.code)}</span></div>
                            <div class="payment-info-text">
                                <div class="payment-name">${escapeHtml(pm.name)}</div>
                                <div class="payment-meta">${escapeHtml(pm.info)}</div>
                            </div>
                        </div>
                        <div class="payment-right">
                            <div class="payment-price">${formatRupiah(finalPrice)}</div>
                            ${pts > 0 ? `<div style="font-size:10px;color:var(--success);font-weight:700;">Potong ${pts.toLocaleString('id-ID')} Pts</div>` : ''}
                        </div>
                    </div>
                `;
            });
            html += '</div>';
        });
        html += '</div>';
        paymentsContainer.innerHTML = html;

        paymentsContainer.querySelectorAll('.payment-item').forEach((item) => {
            item.addEventListener('click', () => {
                paymentsContainer.querySelectorAll('.payment-item').forEach((i) => i.classList.remove('selected'));
                item.classList.add('selected');
                selectedPayment = paymentMethods.find((p) => p.id === item.dataset.pmId) || null;
                updateSummary();
                updateWizard();
            });
        });
    };

    // Nominal filter tabs
    document.querySelectorAll('.nominal-tab-btn').forEach((btn) => {
        btn.addEventListener('click', () => {
            document.querySelectorAll('.nominal-tab-btn').forEach((b) => b.classList.remove('active'));
            btn.classList.add('active');
            const cat = btn.dataset.cat;
            document.querySelectorAll('.product-card').forEach((card) => {
                card.style.display = cat === 'all' || card.dataset.subcat === cat ? '' : 'none';
            });
        });
    });

    // Product selection
    document.querySelectorAll('.product-card').forEach((card) => {
        card.addEventListener('click', () => {
            document.querySelectorAll('.product-card').forEach((c) => c.classList.remove('selected'));
            card.classList.add('selected');
            selectedProduct = products.find((p) => p.id === card.dataset.id) || null;
            renderPayments();
            updateSummary();
            updateWizard();
        });
    });

    // Points toggle
    togglePoints?.addEventListener('change', (e) => {
        usePoints = e.target.checked;
        renderPayments();
        updateSummary();
    });

    // Account field listeners
    document.querySelectorAll('.game-input').forEach((input) => {
        input.addEventListener('input', updateWizard);
        input.addEventListener('change', updateWizard);
    });

    // Voucher check via Rust server API
    voucherBtn?.addEventListener('click', async () => {
        const code = (voucherInput?.value || '').trim();
        if (!code) {
            voucherMsg.style.display = 'block';
            voucherMsg.style.color = 'var(--danger)';
            voucherMsg.textContent = 'Masukkan kode voucher terlebih dahulu!';
            return;
        }
        if (!selectedProduct) {
            voucherMsg.style.display = 'block';
            voucherMsg.style.color = 'var(--danger)';
            voucherMsg.textContent = 'Pilih nominal top-up terlebih dahulu!';
            return;
        }
        try {
            const res = await apiRequest('/api/vouchers/check', {
                method: 'POST',
                body: JSON.stringify({
                    code,
                    product_id: selectedProduct.id,
                    payment_method_id: selectedPayment?.id || null,
                }),
            });
            activeVoucher = res.voucher;
            voucherMsg.style.display = 'block';
            voucherMsg.style.color = 'var(--success)';
            voucherMsg.textContent = res.message;
            updateSummary();
        } catch (err) {
            activeVoucher = null;
            voucherMsg.style.display = 'block';
            voucherMsg.style.color = 'var(--danger)';
            voucherMsg.textContent = err.message;
            updateSummary();
        }
    });

    const collectAccountData = () => {
        const obj = {};
        for (const el of document.querySelectorAll('.game-input')) {
            const fid = el.dataset.fieldId;
            const val = el.value.trim();
            if (el.required && !val) {
                return null;
            }
            obj[fid] = val;
        }
        return obj;
    };

    // Open checkout confirmation modal
    submitBtn?.addEventListener('click', () => {
        const accountData = collectAccountData();
        if (!accountData) {
            openWarning('Data Akun Belum Lengkap', 'Silakan lengkapi seluruh kolom data akun pada Langkah 1.');
            return;
        }
        if (!selectedProduct) {
            openWarning('Nominal Belum Dipilih', 'Silakan pilih nominal top-up pada Langkah 2.');
            return;
        }
        if (!selectedPayment) {
            openWarning('Metode Pembayaran Belum Dipilih', 'Silakan pilih metode pembayaran pada Langkah 3.');
            return;
        }
        const wa = (whatsappInput?.value || '').trim();
        if (wa.length < 9) {
            openWarning('Nomor WhatsApp Tidak Valid', 'Masukkan nomor WhatsApp aktif Anda (minimal 9 digit).');
            return;
        }

        const pricing = calcPricing();
        const targetDisplay = Object.values(accountData).join(' / ');
        modalTable.innerHTML = `
            <div class="modal-detail-row"><span>Layanan</span><strong>${escapeHtml(game.name)}</strong></div>
            <div class="modal-detail-row"><span>Data Tujuan</span><strong style="color:var(--primary);">${escapeHtml(targetDisplay)}</strong></div>
            <div class="modal-detail-row"><span>Item</span><strong>${escapeHtml(selectedProduct.name)}</strong></div>
            <div class="modal-detail-row"><span>Metode Bayar</span><strong>${escapeHtml(selectedPayment.name)}</strong></div>
            <div class="modal-detail-row"><span>WhatsApp</span><strong>${escapeHtml(wa)}</strong></div>
            ${pricing.discount > 0 ? `<div class="modal-detail-row" style="color:var(--success);"><span>Diskon Voucher</span><strong>- ${formatRupiah(pricing.discount)}</strong></div>` : ''}
            ${pricing.ptsUsed > 0 ? `<div class="modal-detail-row" style="color:var(--success);"><span>Potongan Poin</span><strong>- ${formatRupiah(pricing.ptsUsed)}</strong></div>` : ''}
            <div class="modal-detail-row total"><span>Total Tagihan</span><strong style="color:var(--secondary);font-size:18px;">${formatRupiah(pricing.total)}</strong></div>
        `;
        checkoutModal?.classList.add('active');
    });

    const closeCheckoutModal = () => checkoutModal?.classList.remove('active');
    document.getElementById('btn-modal-close')?.addEventListener('click', closeCheckoutModal);
    document.getElementById('btn-modal-cancel')?.addEventListener('click', closeCheckoutModal);

    // Submit authoritative order to Rust server
    modalConfirm?.addEventListener('click', async () => {
        const accountData = collectAccountData();
        if (!accountData || !selectedProduct || !selectedPayment) return;

        modalConfirm.disabled = true;
        modalConfirm.textContent = 'Memproses...';
        try {
            const res = await apiRequest('/api/orders', {
                method: 'POST',
                body: JSON.stringify({
                    game_id: game.id,
                    product_id: selectedProduct.id,
                    payment_method_id: selectedPayment.id,
                    account_data: accountData,
                    whatsapp: whatsappInput.value.trim(),
                    use_points: usePoints,
                    voucher_code: activeVoucher ? activeVoucher.code : null,
                }),
            });
            window.location.href = `/invoice/${encodeURIComponent(res.invoice_id)}`;
        } catch (err) {
            closeCheckoutModal();
            openWarning('Gagal Membuat Pesanan', err.message);
        } finally {
            modalConfirm.disabled = false;
            modalConfirm.textContent = 'Konfirmasi & Bayar';
        }
    });
}

// ============================================================================
// INVOICE PAGE (COUNTDOWN, COPY, PRINT, PAYMENT SIMULATOR)
// ============================================================================

function initInvoicePage() {
    const root = document.querySelector('[data-page="invoice"]');
    if (!root) return;

    const invoiceId = root.dataset.invoiceId;
    const status = root.dataset.status;
    const expiresAt = root.dataset.expiresAt;

    // Countdown timer
    if (status === 'PENDING' && expiresAt) {
        const timerEl = document.getElementById('invoice-countdown-timer');
        const targetMs = new Date(expiresAt).getTime();
        const tick = () => {
            const diff = targetMs - Date.now();
            if (diff <= 0) {
                if (timerEl) timerEl.textContent = '00:00:00';
                return;
            }
            const h = String(Math.floor((diff / 3_600_000) % 24)).padStart(2, '0');
            const m = String(Math.floor((diff / 60_000) % 60)).padStart(2, '0');
            const s = String(Math.floor((diff / 1000) % 60)).padStart(2, '0');
            if (timerEl) timerEl.textContent = `${h}:${m}:${s}`;
        };
        tick();
        setInterval(tick, 1000);
    }

    // Copy buttons
    document.querySelectorAll('[data-copy-target]').forEach((btn) => {
        btn.addEventListener('click', async () => {
            const target = document.getElementById(btn.dataset.copyTarget);
            if (!target) return;
            await navigator.clipboard?.writeText(target.textContent.trim());
            showToast('Berhasil disalin ke clipboard!', 'success');
        });
    });

    // Print receipt
    document.getElementById('btn-print-pdf')?.addEventListener('click', () => window.print());

    // Simulator webhook callbacks
    const simulate = async (newStatus) => {
        try {
            await apiRequest(`/api/orders/${encodeURIComponent(invoiceId)}/simulate`, {
                method: 'POST',
                body: JSON.stringify({ status: newStatus }),
            });
            window.location.reload();
        } catch (err) {
            showToast(err.message, 'error');
        }
    };

    document.getElementById('btn-sim-pay-success')?.addEventListener('click', () => simulate('SUCCESS'));
    document.getElementById('btn-sim-pay-failed')?.addEventListener('click', () => simulate('FAILED'));
}

// ============================================================================
// TRACK PAGE
// ============================================================================

function initTrackPage() {
    document.querySelectorAll('.btn-copy-inv').forEach((btn) => {
        btn.addEventListener('click', async (e) => {
            e.stopPropagation();
            await navigator.clipboard?.writeText(btn.dataset.copyValue || '');
            showToast('Nomor invoice disalin!', 'success');
        });
    });
    document.querySelectorAll('.btn-cs-link').forEach((a) => {
        a.addEventListener('click', (e) => e.stopPropagation());
    });
    document.querySelectorAll('.track-item[data-href]').forEach((card) => {
        card.addEventListener('click', () => {
            window.location.href = card.dataset.href;
        });
    });
}

// ============================================================================
// AUTH PAGES (LOGIN & REGISTER)
// ============================================================================

function initLoginPage() {
    const form = document.getElementById('login-form');
    const errorDiv = document.getElementById('login-error-message');
    form?.addEventListener('submit', async (e) => {
        e.preventDefault();
        errorDiv.style.display = 'none';
        try {
            const res = await apiRequest('/api/auth/login', {
                method: 'POST',
                body: JSON.stringify({
                    identifier: document.getElementById('login-identifier').value.trim(),
                    password: document.getElementById('login-password').value,
                }),
            });
            window.location.href = res.redirect || '/';
        } catch (err) {
            errorDiv.textContent = err.message;
            errorDiv.style.display = 'block';
        }
    });
}

function initRegisterPage() {
    const form = document.getElementById('register-form');
    const errorDiv = document.getElementById('register-error-message');
    form?.addEventListener('submit', async (e) => {
        e.preventDefault();
        errorDiv.style.display = 'none';
        try {
            const res = await apiRequest('/api/auth/register', {
                method: 'POST',
                body: JSON.stringify({
                    phone: document.getElementById('reg-phone').value.trim(),
                    gmail: document.getElementById('reg-gmail').value.trim(),
                    username: document.getElementById('reg-username').value.trim(),
                    password: document.getElementById('reg-password').value,
                    password_confirm_1: document.getElementById('reg-password-confirm-1').value,
                    password_confirm_2: document.getElementById('reg-password-confirm-2').value,
                }),
            });
            window.location.href = res.redirect || '/';
        } catch (err) {
            errorDiv.textContent = err.message;
            errorDiv.style.display = 'block';
        }
    });
}

// ============================================================================
// SETTINGS PAGE
// ============================================================================

function initSettingsPage() {
    const editSection = document.getElementById('edit-profile-section');
    document.getElementById('btn-edit-profile')?.addEventListener('click', () => {
        if (!editSection) return;
        editSection.style.display = editSection.style.display === 'none' ? 'block' : 'none';
    });
    document.getElementById('btn-cancel-edit')?.addEventListener('click', () => {
        if (editSection) editSection.style.display = 'none';
    });

    document.getElementById('btn-logout-settings')?.addEventListener('click', async () => {
        await apiRequest('/api/auth/logout', { method: 'POST' });
        window.location.href = '/';
    });

    // Update profile
    document.getElementById('edit-profile-form')?.addEventListener('submit', async (e) => {
        e.preventDefault();
        const msg = document.getElementById('edit-profile-message');
        try {
            const res = await apiRequest('/api/account/profile', {
                method: 'PUT',
                body: JSON.stringify({
                    username: document.getElementById('edit-username').value.trim(),
                    gmail: document.getElementById('edit-email').value.trim(),
                    phone: document.getElementById('edit-phone').value.trim(),
                }),
            });
            showToast(res.message || 'Profil berhasil disimpan!');
            setTimeout(() => window.location.reload(), 700);
        } catch (err) {
            if (msg) {
                msg.style.display = 'block';
                msg.className = 'badge status-failed';
                msg.textContent = err.message;
            }
        }
    });

    // Change password
    document.getElementById('change-password-form')?.addEventListener('submit', async (e) => {
        e.preventDefault();
        const msg = document.getElementById('password-message');
        try {
            const res = await apiRequest('/api/account/password', {
                method: 'PUT',
                body: JSON.stringify({
                    current_password: document.getElementById('current-password').value,
                    new_password: document.getElementById('new-password').value,
                    confirm_password: document.getElementById('confirm-password').value,
                }),
            });
            showToast(res.message || 'Password berhasil diubah!');
            e.target.reset();
            if (msg) msg.style.display = 'none';
        } catch (err) {
            if (msg) {
                msg.style.display = 'block';
                msg.className = 'badge status-failed';
                msg.textContent = err.message;
            }
        }
    });

    // Delete account
    document.getElementById('btn-delete-account')?.addEventListener('click', async () => {
        if (!window.confirm('Yakin ingin menghapus akun Anda secara permanen?')) return;
        try {
            const res = await apiRequest('/api/account', { method: 'DELETE' });
            window.location.href = res.redirect || '/';
        } catch (err) {
            showToast(err.message, 'error');
        }
    });

    // Filter collapsible & table filters
    const filterToggle = document.getElementById('btn-toggle-filter');
    const filterWrapper = document.getElementById('filter-collapsible-wrapper');
    filterToggle?.addEventListener('click', () => {
        filterWrapper?.classList.toggle('open');
        filterToggle.classList.toggle('open');
    });

    const searchEl = document.getElementById('input-search-product');
    const startEl = document.getElementById('input-filter-start-date');
    const endEl = document.getElementById('input-filter-end-date');
    const statusEl = document.getElementById('select-filter-status');

    const filterRows = () => {
        const q = (searchEl?.value || '').trim().toLowerCase();
        const start = startEl?.value || '';
        const end = endEl?.value || '';
        const status = statusEl?.value || 'ALL';

        document.querySelectorAll('#settings-tx-tbody .tx-row').forEach((row) => {
            const matchQ = !q || (row.dataset.search || '').includes(q);
            const matchStatus = status === 'ALL' || row.dataset.status === status;
            const rDate = row.dataset.date || '';
            const matchStart = !start || rDate >= start;
            const matchEnd = !end || rDate <= end;
            row.style.display = matchQ && matchStatus && matchStart && matchEnd ? '' : 'none';
        });
    };

    [searchEl, startEl, endEl, statusEl].forEach((el) => {
        el?.addEventListener('input', filterRows);
        el?.addEventListener('change', filterRows);
    });
    document.getElementById('btn-reset-filters')?.addEventListener('click', () => {
        if (searchEl) searchEl.value = '';
        if (startEl) startEl.value = '';
        if (endEl) endEl.value = '';
        if (statusEl) statusEl.value = 'ALL';
        filterRows();
    });
}

// ============================================================================
// ADMIN DASHBOARD PAGE
// ============================================================================

function initAdminPage() {
    const root = document.getElementById('admin-root');
    if (!root) return;

    const games = JSON.parse(root.dataset.games || '[]');
    const products = JSON.parse(root.dataset.products || '[]');

    // Tab switching with sessionStorage memory across reloads
    const activateTab = (tabName) => {
        document.querySelectorAll('.admin-tab-btn').forEach((b) => {
            b.classList.toggle('active', b.dataset.tab === tabName);
        });
        document.querySelectorAll('.admin-panel').forEach((p) => {
            p.classList.toggle('active', p.id === `panel-${tabName}`);
        });
        sessionStorage.setItem('zaki_admin_tab', tabName);
    };

    document.querySelectorAll('.admin-tab-btn').forEach((btn) => {
        btn.addEventListener('click', () => activateTab(btn.dataset.tab));
    });
    const savedTab = sessionStorage.getItem('zaki_admin_tab');
    if (savedTab) activateTab(savedTab);

    // 1. Transactions search & status buttons
    document.getElementById('admin-tx-search')?.addEventListener('input', (e) => {
        const q = e.target.value.trim().toLowerCase();
        document.querySelectorAll('.admin-tx-row').forEach((row) => {
            row.style.display = !q || (row.dataset.search || '').includes(q) ? '' : 'none';
        });
    });

    document.querySelectorAll('.btn-tx-status').forEach((btn) => {
        btn.addEventListener('click', async () => {
            try {
                await apiRequest(`/api/admin/transactions/${encodeURIComponent(btn.dataset.id)}/status`, {
                    method: 'PATCH',
                    body: JSON.stringify({ status: btn.dataset.status }),
                });
                showToast('Status transaksi diperbarui!');
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });

    // 2. Games CRUD
    const gameFormBox = document.getElementById('admin-game-form-container');
    const gameForm = document.getElementById('admin-game-form');
    document.getElementById('btn-admin-add-game')?.addEventListener('click', () => {
        gameForm?.reset();
        document.getElementById('form-game-id').value = '';
        document.getElementById('game-form-title').textContent = 'Tambah Game Baru';
        if (gameFormBox) gameFormBox.style.display = 'block';
    });
    document.getElementById('btn-game-form-cancel')?.addEventListener('click', () => {
        if (gameFormBox) gameFormBox.style.display = 'none';
    });
    document.querySelectorAll('.btn-edit-game').forEach((btn) => {
        btn.addEventListener('click', () => {
            const g = games.find((x) => x.id === btn.dataset.id);
            if (!g) return;
            document.getElementById('form-game-id').value = g.id;
            document.getElementById('form-game-name').value = g.name;
            document.getElementById('form-game-slug').value = g.slug;
            document.getElementById('form-game-category').value = g.category;
            document.getElementById('form-game-banner').value = g.banner;
            document.getElementById('form-game-desc').value = g.description;
            document.getElementById('form-game-fields').value = JSON.stringify(g.fields || []);
            document.getElementById('game-form-title').textContent = `Edit Game: ${g.name}`;
            if (gameFormBox) gameFormBox.style.display = 'block';
        });
    });
    gameForm?.addEventListener('submit', async (e) => {
        e.preventDefault();
        try {
            const fields = JSON.parse(document.getElementById('form-game-fields').value);
            await apiRequest('/api/admin/games', {
                method: 'POST',
                body: JSON.stringify({
                    id: document.getElementById('form-game-id').value || null,
                    name: document.getElementById('form-game-name').value.trim(),
                    slug: document.getElementById('form-game-slug').value.trim(),
                    category: document.getElementById('form-game-category').value,
                    banner: document.getElementById('form-game-banner').value.trim(),
                    description: document.getElementById('form-game-desc').value.trim(),
                    fields,
                }),
            });
            showToast('Game berhasil disimpan!');
            window.location.reload();
        } catch (err) {
            showToast(err.message, 'error');
        }
    });
    document.querySelectorAll('.btn-toggle-game').forEach((btn) => {
        btn.addEventListener('click', async () => {
            try {
                await apiRequest(`/api/admin/games/${encodeURIComponent(btn.dataset.id)}/toggle`, {
                    method: 'PATCH',
                    body: JSON.stringify({ is_active: btn.dataset.active === 'true' }),
                });
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });
    document.querySelectorAll('.btn-delete-game').forEach((btn) => {
        btn.addEventListener('click', async () => {
            if (!window.confirm('Hapus game ini beserta seluruh produknya?')) return;
            try {
                await apiRequest(`/api/admin/games/${encodeURIComponent(btn.dataset.id)}`, {
                    method: 'DELETE',
                });
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });

    // 3. Products CRUD
    const gameSelector = document.getElementById('admin-product-game-selector');
    const filterProductsByGame = () => {
        const gid = gameSelector?.value || '';
        document.querySelectorAll('.admin-product-row').forEach((row) => {
            row.style.display = !gid || row.dataset.gameId === gid ? '' : 'none';
        });
    };
    gameSelector?.addEventListener('change', filterProductsByGame);
    filterProductsByGame();

    const prodFormBox = document.getElementById('admin-product-form-container');
    const prodForm = document.getElementById('admin-product-form');
    document.getElementById('btn-admin-add-product')?.addEventListener('click', () => {
        prodForm?.reset();
        document.getElementById('form-product-id').value = '';
        document.getElementById('product-form-title').textContent = 'Tambah Nominal Baru';
        if (prodFormBox) prodFormBox.style.display = 'block';
    });
    document.getElementById('btn-product-form-cancel')?.addEventListener('click', () => {
        if (prodFormBox) prodFormBox.style.display = 'none';
    });
    document.querySelectorAll('.btn-edit-product').forEach((btn) => {
        btn.addEventListener('click', () => {
            const p = products.find((x) => x.id === btn.dataset.id);
            if (!p) return;
            document.getElementById('form-product-id').value = p.id;
            document.getElementById('form-product-name').value = p.name;
            document.getElementById('form-product-price').value = p.price;
            document.getElementById('form-product-sku').value = p.buyer_sku_code;
            document.getElementById('form-product-popular').checked = !!p.is_popular;
            document.getElementById('product-form-title').textContent = `Edit Produk: ${p.name}`;
            if (prodFormBox) prodFormBox.style.display = 'block';
        });
    });
    prodForm?.addEventListener('submit', async (e) => {
        e.preventDefault();
        try {
            await apiRequest('/api/admin/products', {
                method: 'POST',
                body: JSON.stringify({
                    id: document.getElementById('form-product-id').value || null,
                    game_id: gameSelector.value,
                    name: document.getElementById('form-product-name').value.trim(),
                    price: Number(document.getElementById('form-product-price').value),
                    buyer_sku_code: document.getElementById('form-product-sku').value.trim(),
                    is_popular: document.getElementById('form-product-popular').checked,
                }),
            });
            showToast('Produk berhasil disimpan!');
            window.location.reload();
        } catch (err) {
            showToast(err.message, 'error');
        }
    });
    document.querySelectorAll('.btn-delete-product').forEach((btn) => {
        btn.addEventListener('click', async () => {
            if (!window.confirm('Hapus produk nominal ini?')) return;
            try {
                await apiRequest(`/api/admin/products/${encodeURIComponent(btn.dataset.id)}`, {
                    method: 'DELETE',
                });
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });

    // 4. Payments toggle
    document.querySelectorAll('.btn-toggle-payment').forEach((btn) => {
        btn.addEventListener('click', async () => {
            try {
                await apiRequest(`/api/admin/payments/${encodeURIComponent(btn.dataset.id)}/toggle`, {
                    method: 'PATCH',
                    body: JSON.stringify({ is_active: btn.dataset.active === 'true' }),
                });
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });

    // 5. Users points update
    document.querySelectorAll('.btn-save-points').forEach((btn) => {
        btn.addEventListener('click', async () => {
            const username = btn.dataset.username;
            const input = document.querySelector(`.input-user-points[data-username="${CSS.escape(username)}"]`);
            if (!input) return;
            try {
                await apiRequest(`/api/admin/users/${encodeURIComponent(username)}/points`, {
                    method: 'PUT',
                    body: JSON.stringify({ points: Number(input.value) }),
                });
                showToast(`Poin ${username} diperbarui!`);
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });

    // 6. Vouchers CRUD
    const vFormBox = document.getElementById('admin-voucher-form-container');
    const vForm = document.getElementById('admin-voucher-form');
    document.getElementById('btn-admin-add-voucher')?.addEventListener('click', () => {
        vForm?.reset();
        document.getElementById('form-voucher-id').value = '';
        if (vFormBox) vFormBox.style.display = 'block';
    });
    document.getElementById('btn-voucher-form-cancel')?.addEventListener('click', () => {
        if (vFormBox) vFormBox.style.display = 'none';
    });
    vForm?.addEventListener('submit', async (e) => {
        e.preventDefault();
        try {
            await apiRequest('/api/admin/vouchers', {
                method: 'POST',
                body: JSON.stringify({
                    id: document.getElementById('form-voucher-id').value || null,
                    code: document.getElementById('form-voucher-code').value.trim(),
                    type: document.getElementById('form-voucher-type').value,
                    value: Number(document.getElementById('form-voucher-value').value),
                    max_usage: Number(document.getElementById('form-voucher-max').value),
                }),
            });
            showToast('Voucher berhasil disimpan!');
            window.location.reload();
        } catch (err) {
            showToast(err.message, 'error');
        }
    });
    document.querySelectorAll('.btn-delete-voucher').forEach((btn) => {
        btn.addEventListener('click', async () => {
            if (!window.confirm('Hapus kode voucher ini?')) return;
            try {
                await apiRequest(`/api/admin/vouchers/${encodeURIComponent(btn.dataset.id)}`, {
                    method: 'DELETE',
                });
                window.location.reload();
            } catch (err) {
                showToast(err.message, 'error');
            }
        });
    });

    // 7. API Config & Reseller Sync
    document.getElementById('admin-apiconfig-form')?.addEventListener('submit', async (e) => {
        e.preventDefault();
        try {
            await apiRequest('/api/admin/api-config', {
                method: 'PUT',
                body: JSON.stringify({
                    provider_name: document.getElementById('form-api-provider').value.trim(),
                    api_url: document.getElementById('form-api-url').value.trim(),
                    api_key: document.getElementById('form-api-key').value.trim(),
                    secret_key: document.getElementById('form-api-secret').value.trim(),
                    balance: Number(document.getElementById('form-api-balance').value),
                }),
            });
            showToast('Konfigurasi API disimpan!');
            window.location.reload();
        } catch (err) {
            showToast(err.message, 'error');
        }
    });
    document.getElementById('btn-sync-products')?.addEventListener('click', async () => {
        try {
            const res = await apiRequest('/api/admin/sync-products', { method: 'POST' });
            showToast(res.message || 'Sinkronisasi berhasil!');
            setTimeout(() => window.location.reload(), 800);
        } catch (err) {
            showToast(err.message, 'error');
        }
    });
    document.getElementById('btn-clear-api-logs')?.addEventListener('click', async () => {
        try {
            await apiRequest('/api/admin/api-logs/clear', { method: 'POST' });
            window.location.reload();
        } catch (err) {
            showToast(err.message, 'error');
        }
    });
}

// ============================================================================
// BOOTSTRAP
// ============================================================================

document.addEventListener('DOMContentLoaded', () => {
    initGlobalShell();
    refreshIcons();

    const page = document.querySelector('[data-page]')?.dataset.page;
    switch (page) {
        case 'home':
            initHomePage();
            break;
        case 'detail':
            initDetailPage();
            break;
        case 'invoice':
            initInvoicePage();
            break;
        case 'track':
            initTrackPage();
            break;
        case 'login':
            initLoginPage();
            break;
        case 'register':
            initRegisterPage();
            break;
        case 'settings':
            initSettingsPage();
            break;
        case 'admin':
            initAdminPage();
            break;
        default:
            break;
    }
});
