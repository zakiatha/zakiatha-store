// js/views/detail.js
// Game Detail View - Handles dynamic forms, nominals grid, payment calculations, and checkout modal with points integration

// Helper to normalize phone numbers
function normalizePhoneNumber(phone) {
    let clean = phone.replace(/[^0-9+]/g, '');
    if (clean.startsWith('+62')) {
        clean = '0' + clean.slice(3);
    } else if (clean.startsWith('62')) {
        clean = '0' + clean.slice(2);
    }
    return clean;
}

const detailView = {
    // Helper to get help instructions based on game slug
    getGameInstructions: function(slug) {
        switch(slug) {
            case 'mobile-legends':
                return 'Untuk mengetahui User ID Anda, silakan klik menu profil di bagian pojok kiri atas pada menu utama game. User ID akan terlihat di bawah Nickname Anda. Silakan masukkan User ID dan Zone ID Anda untuk mengisi. Contoh: 12345678 (1234).';
            case 'free-fire':
                return 'Untuk menemukan Player ID Anda, ketuk profil Anda di pojok kiri atas menu utama game. Player ID Anda terletak di bawah nama karakter Anda. Silakan masukkan Player ID Anda di sini.';
            case 'pubg-mobile':
                return 'Untuk menemukan Character ID PUBG Mobile Anda, buka profil Anda di dalam game. Karakter ID berupa deretan angka yang terletak di bagian atas profil Anda.';
            case 'valorant':
                return 'Masukkan Riot ID dan Tagline Anda. Anda dapat menemukannya di klien Riot Games atau di dalam game (arahkan kursor ke nama profil Anda). Formatnya harus berupa Username#Tagline. Contoh: Budi#ID1.';
            case 'genshin-impact':
                return 'UID dapat ditemukan di pojok kanan bawah layar game atau di menu Paimon di bawah nama profil Anda. Pastikan Anda memilih server yang benar agar Diamond masuk ke akun Anda.';
            default:
                return 'Masukkan detail akun Anda dengan benar. Proses pengisian top-up akan diproses otomatis berdasarkan data yang Anda masukkan.';
        }
    },

    // Render function
    render: function(container, params) {
        const slug = params.slug;
        const game = window.dbService.getGameBySlug(slug);
        
        if (!game) {
            container.innerHTML = `
                <div class="card-glass" style="padding: 48px; text-align: center; max-width: 500px; margin: 40px auto;">
                    <i data-lucide="alert-circle" style="width: 48px; height: 48px; color: var(--danger); margin-bottom: 16px;"></i>
                    <h3 style="margin-bottom: 8px;">Game Tidak Ditemukan</h3>
                    <p style="color: var(--text-secondary); margin-bottom: 20px;">Maaf, game yang Anda cari tidak terdaftar di sistem kami.</p>
                    <a href="#home" class="btn-grad">Kembali ke Home</a>
                </div>
            `;
            if (window.lucide) window.lucide.createIcons();
            return;
        }

        // Fetch products and payment methods from DB
        const products = window.dbService.getProducts(game.id);
        const paymentMethods = window.dbService.getPaymentMethods();
        
        // State for this view selection
        let selectedProduct = null;
        let selectedPayment = null;
        let usePoints = false;
        let activeVoucher = null;
        let voucherDiscount = 0;
        
        // Helper to recalculate voucher discount when product/payment changes
        const recalculateVoucherDiscount = () => {
            if (!activeVoucher || !selectedProduct) {
                voucherDiscount = 0;
                return;
            }
            let feeAmount = 0;
            if (selectedPayment) {
                if (selectedPayment.feeType === 'percent') {
                    feeAmount = selectedProduct.price * (selectedPayment.feeValue / 100);
                } else if (selectedPayment.feeType === 'flat') {
                    feeAmount = selectedPayment.feeValue;
                }
            }
            const baseTotal = selectedProduct.price + feeAmount;
            if (activeVoucher.type === 'percent') {
                voucherDiscount = Math.round(baseTotal * (activeVoucher.value / 100));
            } else {
                voucherDiscount = Math.min(activeVoucher.value, baseTotal);
            }
            
            const mainVoucherMsg = document.getElementById('detail-voucher-message');
            if (mainVoucherMsg && mainVoucherMsg.style.display === 'block') {
                mainVoucherMsg.textContent = `Voucher berhasil digunakan! Potongan ${window.formatRupiah(voucherDiscount)}`;
            }
        };

        // Helper to update the real-time checkout summary box in Step 4
        const updateCheckoutSummary = () => {
            const summaryContainer = document.getElementById('checkout-summary-container');
            if (!summaryContainer) return;

            if (!selectedProduct || !selectedPayment) {
                summaryContainer.style.display = 'none';
                return;
            }

            summaryContainer.style.display = 'flex';

            // Calculate admin fee
            let feeAmount = 0;
            if (selectedPayment.feeType === 'percent') {
                feeAmount = selectedProduct.price * (selectedPayment.feeValue / 100);
            } else if (selectedPayment.feeType === 'flat') {
                feeAmount = selectedPayment.feeValue;
            }

            const baseTotal = selectedProduct.price + feeAmount;

            // Points
            const session = window.getSession();
            let userPoints = 0;
            if (session) {
                const userObj = window.dbService.getUserByUsername(session.username);
                userPoints = userObj ? userObj.points : 0;
            }
            const pointsToUse = usePoints ? Math.min(userPoints, baseTotal) : 0;

            // Recalculate voucher discount
            if (activeVoucher) {
                if (activeVoucher.type === 'percent') {
                    voucherDiscount = Math.round(baseTotal * (activeVoucher.value / 100));
                } else {
                    voucherDiscount = Math.min(activeVoucher.value, baseTotal);
                }
            } else {
                voucherDiscount = 0;
            }

            const finalTotal = Math.max(0, baseTotal - pointsToUse - voucherDiscount);

            summaryContainer.innerHTML = `
                <div style="font-weight: 700; font-size: 14px; border-bottom: 1px solid var(--border-color); padding-bottom: 6px; color: var(--text-primary); display: flex; align-items: center; gap: 6px;">
                    <i data-lucide="receipt" style="width: 16px; height: 16px; color: var(--primary);"></i>
                    <span>Detail Rincian Pembayaran</span>
                </div>
                <div style="display: flex; justify-content: space-between; font-size: 13px; color: var(--text-secondary);">
                    <span>Produk:</span>
                    <span style="font-weight: 600; color: var(--text-primary);">${selectedProduct.name}</span>
                </div>
                <div style="display: flex; justify-content: space-between; font-size: 13px; color: var(--text-secondary);">
                    <span>Harga:</span>
                    <span>${window.formatRupiah(selectedProduct.price)}</span>
                </div>
                <div style="display: flex; justify-content: space-between; font-size: 13px; color: var(--text-secondary);">
                    <span>Biaya Admin:</span>
                    <span>${window.formatRupiah(feeAmount)}</span>
                </div>
                ${voucherDiscount > 0 ? `
                <div style="display: flex; justify-content: space-between; font-size: 13px; color: var(--success); font-weight: 600;">
                    <span>Diskon Voucher (${activeVoucher.code}):</span>
                    <span>- ${window.formatRupiah(voucherDiscount)}</span>
                </div>
                ` : ''}
                ${pointsToUse > 0 ? `
                <div style="display: flex; justify-content: space-between; font-size: 13px; color: var(--success); font-weight: 600;">
                    <span>Potongan Poin:</span>
                    <span>- ${window.formatRupiah(pointsToUse)}</span>
                </div>
                ` : ''}
                <div style="display: flex; justify-content: space-between; font-size: 13px; color: var(--text-secondary);">
                    <span>Metode Pembayaran:</span>
                    <span style="font-weight: 600; color: var(--secondary);">${selectedPayment.name}</span>
                </div>
                <div style="display: flex; justify-content: space-between; font-size: 14px; font-weight: 800; border-top: 1px solid var(--border-color); padding-top: 8px; color: var(--text-primary); margin-top: 4px;">
                    <span>Total Tagihan:</span>
                    <span style="color: var(--secondary); font-size: 16px;">${window.formatRupiah(finalTotal)}</span>
                </div>
            `;
            if (window.lucide) window.lucide.createIcons();
        };

        const texts = {
            step1: "Masukkan Data Akun",
            step2: "Pilih Nominal Top-Up",
            step3: "Pilih Metode Pembayaran",
            step4: "Konfirmasi & Beli",
            phone_label: "Nomor WhatsApp",
            phone_help: "Invoice dan bukti pembayaran akan dikirimkan ke nomor WhatsApp ini.",
            submit_btn: "Beli Sekarang",
            voucher_label: "Kode Voucher (Opsional)",
            voucher_btn: "Gunakan",
            voucher_placeholder: "Contoh: PROMO10",
            no_products: "Tidak ada produk tersedia.",
            select_nominal_first: "Silakan pilih nominal top-up terlebih dahulu untuk melihat metode pembayaran dan harga.",
            help_title: "Petunjuk Pengisian"
        };

        // Render view structure
        container.innerHTML = `
            <div class="detail-layout">
                <!-- Left Column: Game Details & Help Sidebar -->
                <aside class="detail-game-sidebar">
                    <div class="card-glass detail-game-card">
                        <img src="${game.banner}" alt="${game.name}" class="detail-banner">
                        <h1 class="detail-game-title">${game.name}</h1>
                        <p class="detail-game-desc">${game.description}</p>
                        
                        <div class="help-box">
                            <h4 class="help-box-title">
                                <i data-lucide="help-circle" style="width: 16px; height: 16px; color: var(--primary);"></i>
                                <span>${texts.help_title}</span>
                            </h4>
                            <p class="help-box-content">${this.getGameInstructions(game.slug)}</p>
                        </div>
                    </div>
                </aside>
                
                <!-- Right Column: Step by Step Process -->
                <div class="detail-steps">
                    <!-- Step Progress Wizard Bar -->
                    <div class="card-glass step-wizard-bar" style="margin-bottom: 20px; padding: 14px 20px; display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap;">
                        <div class="step-wizard-item active" id="wizard-step-1">
                            <span class="wizard-circle">1</span>
                            <span class="wizard-label">Akun</span>
                        </div>
                        <div class="wizard-connector"></div>
                        <div class="step-wizard-item" id="wizard-step-2">
                            <span class="wizard-circle">2</span>
                            <span class="wizard-label">Nominal</span>
                        </div>
                        <div class="wizard-connector"></div>
                        <div class="step-wizard-item" id="wizard-step-3">
                            <span class="wizard-circle">3</span>
                            <span class="wizard-label">Metode</span>
                        </div>
                        <div class="wizard-connector"></div>
                        <div class="step-wizard-item" id="wizard-step-4">
                            <span class="wizard-circle">4</span>
                            <span class="wizard-label">Beli</span>
                        </div>
                    </div>
                    
                    <!-- Step 1: Account Fields -->
                    <div class="card-glass step-card" id="step-account">
                        <div class="step-header" style="display: flex; justify-content: space-between; align-items: center; width: 100%; flex-wrap: wrap; gap: 8px;">
                            <div style="display: flex; align-items: center; gap: 12px;">
                                <div class="step-num">1</div>
                                <h2 class="step-title" style="margin: 0;">${texts.step1}</h2>
                            </div>
                            <button id="btn-show-id-guide" style="background: rgba(139, 92, 246, 0.1); border: 1px solid rgba(139, 92, 246, 0.3); color: var(--primary); font-size: 11px; padding: 4px 10px; border-radius: var(--radius-full); cursor: pointer; font-weight: 600; display: inline-flex; align-items: center; gap: 4px; transition: var(--transition-fast);">
                                <i data-lucide="help-circle" style="width: 14px; height: 14px;"></i>
                                <span>Petunjuk User ID</span>
                            </button>
                        </div>
                        <div class="step-content">
                            <div id="dynamic-fields-container">
                                <!-- Dynamically generated fields -->
                            </div>
                        </div>
                    </div>
                    
                    <!-- Step 2: Product Nominal Grid -->
                    <div class="card-glass step-card" id="step-nominals">
                        <div class="step-header">
                            <div class="step-num">2</div>
                            <h2 class="step-title">${texts.step2}</h2>
                        </div>
                        <div class="step-content">
                            <div class="product-grid" id="product-grid-container">
                                <!-- Dynamically generated products -->
                            </div>
                        </div>
                    </div>
                    
                    <!-- Step 3: Payment Accordion -->
                    <div class="card-glass step-card" id="step-payment">
                        <div class="step-header">
                            <div class="step-num">3</div>
                            <h2 class="step-title">${texts.step3}</h2>
                        </div>
                        <div class="step-content">
                            <div id="payment-methods-container">
                                <p style="color: var(--text-secondary); text-align: center; padding: 20px;">${texts.select_nominal_first}</p>
                            </div>
                            <div id="points-usage-container" style="display: none; margin-top: 20px;">
                                <!-- Points toggle checkbox rendered dynamically -->
                            </div>
                        </div>
                    </div>
                    
                    <!-- Step 4: Contact & Purchase -->
                    <div class="card-glass step-card" id="step-purchase">
                        <div class="step-header">
                            <div class="step-num">4</div>
                            <h2 class="step-title">${texts.step4}</h2>
                        </div>
                        <div class="step-content" style="display: flex; flex-direction: column; gap: 20px;">
                            <!-- Voucher Input Section -->
                            <div class="form-group" id="detail-voucher-container">
                                <label for="detail-voucher-input">${texts.voucher_label}</label>
                                <div style="display: flex; gap: 8px;">
                                    <input type="text" id="detail-voucher-input" class="form-input" placeholder="${texts.voucher_placeholder}" style="text-transform: uppercase;">
                                    <button id="btn-apply-voucher" class="btn-grad" style="padding: 12px 20px; margin: 0; white-space: nowrap; height: auto;">${texts.voucher_btn}</button>
                                </div>
                                <div id="detail-voucher-message" style="font-size: 11px; margin-top: 6px; display: none; font-weight: 600;"></div>
                            </div>
 
                            <!-- Real-time Checkout Summary Box -->
                            <div id="checkout-summary-container" style="display: none; padding: 16px; border: 1px dashed var(--border-color); border-radius: var(--radius-md); background: rgba(255,255,255,0.02); display: flex; flex-direction: column; gap: 8px;">
                                <!-- Populated dynamically by updateCheckoutSummary() -->
                            </div>
 
                            <div class="form-group">
                                <label for="customer-whatsapp">${texts.phone_label}</label>
                                <input type="tel" id="customer-whatsapp" class="form-input" placeholder="Contoh: 081234567890" required>
                                <p style="font-size: 11px; color: var(--text-muted);">${texts.phone_help}</p>
                            </div>
                            
                            <button id="btn-submit-order" class="btn-grad" style="width: 100%; padding: 16px;">
                                <span>${texts.submit_btn}</span>
                            </button>

                            <!-- Trust Badges & Guarantee Banner -->
                            <div class="trust-guarantee-box" style="margin-top: 8px; padding: 12px; background: rgba(16, 185, 129, 0.05); border: 1px solid rgba(16, 185, 129, 0.15); border-radius: var(--radius-md); text-align: center;">
                                <div style="display: flex; align-items: center; justify-content: center; gap: 6px; font-size: 12px; font-weight: 700; color: var(--success); margin-bottom: 6px;">
                                    <i data-lucide="shield-check" style="width: 16px; height: 16px;"></i>
                                    <span>🔒 Transaksi 100% Aman &amp; Terenkripsi</span>
                                </div>
                                <p style="font-size: 10px; color: var(--text-muted); margin: 0;">
                                    Didukung oleh mitra pembayaran resmi: QRIS, DANA, OVO, GoPay, ShopeePay, Virtual Account Bank &amp; Retail.
                                </p>
                            </div>
                        </div>
                    </div>
                    
                </div>
            </div>
            
            <!-- Global Checkout Modal Overlay -->
            <div id="checkout-modal" class="modal-overlay">
                <div class="card-glass modal-card">
                    <button id="btn-modal-close" class="modal-close-btn">
                        <i data-lucide="x" style="width: 24px; height: 24px;"></i>
                    </button>
                    <h3 class="modal-title gradient-text">Detail Pembelian</h3>
                    
                    <!-- Verification Loader (Simulated API Check) -->
                    <div id="modal-loader" style="display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 30px 0; gap: 16px;">
                        <div style="width: 40px; height: 40px; border: 3px solid rgba(139, 92, 246, 0.1); border-top-color: var(--primary); border-radius: 50%; animation: spin 1s linear infinite;"></div>
                        <p style="color: var(--text-secondary); font-size: 14px; font-weight: 600;">Memverifikasi Akun/Data...</p>
                    </div>
                    
                    <!-- Modal Details Content (Shown after load) -->
                    <div id="modal-content" style="display: none;">
                        <div class="modal-details" id="checkout-details-table">
                            <!-- Dynamic summary rows -->
                        </div>
                        <div class="modal-actions">
                            <button id="btn-modal-cancel" class="modal-btn-cancel">Batal</button>
                            <button id="btn-modal-confirm" class="modal-btn-confirm">Konfirmasi</button>
                        </div>
                    </div>
                </div>
            </div>
        `;
        
        // Elements references
        const fieldsContainer = document.getElementById('dynamic-fields-container');
        const productsContainer = document.getElementById('product-grid-container');
        const paymentsContainer = document.getElementById('payment-methods-container');
        const pointsContainer = document.getElementById('points-usage-container');
        const whatsappInput = document.getElementById('customer-whatsapp');
        const submitBtn = document.getElementById('btn-submit-order');
        
        const mainVoucherInput = document.getElementById('detail-voucher-input');
        const mainVoucherApplyBtn = document.getElementById('btn-apply-voucher');
        const mainVoucherMsg = document.getElementById('detail-voucher-message');
        
        // Modal references
        const modalOverlay = document.getElementById('checkout-modal');
        const modalLoader = document.getElementById('modal-loader');
        const modalContent = document.getElementById('modal-content');
        const modalTable = document.getElementById('checkout-details-table');
        const modalClose = document.getElementById('btn-modal-close');
        const modalCancel = document.getElementById('btn-modal-cancel');
        const modalConfirm = document.getElementById('btn-modal-confirm');
        
        // Apply voucher handler on main page
        mainVoucherApplyBtn.onclick = () => {
            const code = mainVoucherInput.value.trim();
            if (!code) {
                mainVoucherMsg.style.display = 'block';
                mainVoucherMsg.style.color = 'var(--danger)';
                mainVoucherMsg.textContent = 'Masukkan kode voucher terlebih dahulu!';
                return;
            }
            if (!selectedProduct) {
                mainVoucherMsg.style.display = 'block';
                mainVoucherMsg.style.color = 'var(--danger)';
                mainVoucherMsg.textContent = 'Pilih nominal top-up terlebih dahulu!';
                return;
            }
            
            // If another voucher is already active, release its usage first
            if (activeVoucher) {
                activeVoucher.usageCount = Math.max(0, activeVoucher.usageCount - 1);
                window.dbService.saveVoucher(activeVoucher);
            }

            const checkResult = window.dbService.checkVoucher(code);
            if (checkResult.success) {
                activeVoucher = checkResult.voucher;
                
                // Immediately increment usage count as it is applied
                activeVoucher.usageCount += 1;
                window.dbService.saveVoucher(activeVoucher);

                recalculateVoucherDiscount();
                mainVoucherMsg.style.display = 'block';
                mainVoucherMsg.style.color = 'var(--success)';
                mainVoucherMsg.textContent = `Voucher berhasil digunakan! Potongan ${window.formatRupiah(voucherDiscount)}`;
                
                updateCheckoutSummary();
            } else {
                activeVoucher = null;
                voucherDiscount = 0;
                mainVoucherMsg.style.display = 'block';
                mainVoucherMsg.style.color = 'var(--danger)';
                mainVoucherMsg.textContent = checkResult.message;
                
                updateCheckoutSummary();
            }
        };
        
        // ----------------------------------------------------
        // 1. DYNAMIC INPUT FIELDS GENERATION
        // ----------------------------------------------------
        fieldsContainer.innerHTML = game.fields.map(field => {
            if (field.type === 'select') {
                return `
                    <div class="form-group">
                        <label for="input-${field.id}">${field.label}</label>
                        <select id="input-${field.id}" class="form-input form-select game-input" required>
                            <option value="" disabled selected>Pilih ${field.label}</option>
                            ${field.options.map(opt => `<option value="${opt}">${opt}</option>`).join('')}
                        </select>
                    </div>
                `;
            } else {
                return `
                    <div class="form-group">
                        <label for="input-${field.id}">${field.label}</label>
                        <input type="text" id="input-${field.id}" class="form-input game-input" placeholder="${field.placeholder}" required>
                    </div>
                `;
            }
        }).join('');
        
        // ----------------------------------------------------
        // 2. DYNAMIC NOMINALS GENERATION & CATEGORY FILTER TABS
        // ----------------------------------------------------
        if (products.length === 0) {
            productsContainer.innerHTML = `<p style="color: var(--text-secondary); padding: 20px; text-align: center;">Tidak ada produk tersedia.</p>`;
        } else {
            // Render Filter Tabs above product grid
            let tabsContainer = document.getElementById('nominal-tabs-wrapper');
            if (!tabsContainer) {
                tabsContainer = document.createElement('div');
                tabsContainer.id = 'nominal-tabs-wrapper';
                tabsContainer.className = 'nominal-filter-tabs';
                productsContainer.parentNode.insertBefore(tabsContainer, productsContainer);
            }

            tabsContainer.innerHTML = `
                <button class="nominal-tab-btn active" data-cat="all">Semua Nominal</button>
                <button class="nominal-tab-btn" data-cat="pass">Pass / Membership</button>
                <button class="nominal-tab-btn" data-cat="reguler">Diamond / Cash</button>
            `;

            const renderFilteredProducts = (categoryFilter = 'all') => {
                const filtered = products.filter(prod => {
                    if (categoryFilter === 'all') return true;
                    const lname = prod.name.toLowerCase();
                    if (categoryFilter === 'pass') {
                        return lname.includes('pass') || lname.includes('membership') || lname.includes('weekly') || lname.includes('starlight');
                    }
                    if (categoryFilter === 'reguler') {
                        return !lname.includes('pass') && !lname.includes('membership') && !lname.includes('weekly');
                    }
                    return true;
                });

                const displayProducts = filtered.length > 0 ? filtered : products;

                productsContainer.innerHTML = displayProducts.map((prod, idx) => {
                    const hasDiscount = prod.originalPrice > prod.price;
                    const isBestValue = hasDiscount && (prod.originalPrice - prod.price > 5000);
                    const delay = (idx * 0.04).toFixed(2);
                    const isSelected = selectedProduct && selectedProduct.id === prod.id;
                    return `
                        <div class="product-card stagger-card ${isSelected ? 'selected' : ''}" data-id="${prod.id}" style="animation-delay: ${delay}s;">
                            ${prod.isPopular ? `<div class="product-card-badge-container"><span class="badge popular">Populer</span></div>` : ''}
                            ${isBestValue && !prod.isPopular ? `<div class="product-card-badge-container"><span class="badge best-value">Best Value</span></div>` : ''}
                            <div class="product-card-title">${prod.name}</div>
                            <div class="product-card-price-wrapper">
                                ${hasDiscount ? `<div class="product-card-original-price">${window.formatRupiah(prod.originalPrice)}</div>` : ''}
                                <div class="product-card-price">${window.formatRupiah(prod.price)}</div>
                            </div>
                        </div>
                    `;
                }).join('');

                // Add click listeners to product cards
                document.querySelectorAll('.product-card').forEach(card => {
                    card.addEventListener('click', () => {
                        document.querySelectorAll('.product-card').forEach(c => c.classList.remove('selected'));
                        card.classList.add('selected');
                        
                        const prodId = card.getAttribute('data-id');
                        selectedProduct = products.find(p => p.id === prodId);
                        
                        recalculateVoucherDiscount();
                        renderPayments();
                        validateForm();
                        
                        document.querySelectorAll('.product-card').forEach(c => {
                            if (c !== card) {
                                c.style.borderColor = 'var(--border-color)';
                                c.style.boxShadow = '';
                            }
                        });
                        card.style.borderColor = 'var(--primary)';
                        card.style.boxShadow = 'var(--shadow-glow)';
                    });
                });
            };

            renderFilteredProducts('all');

            // Tab click handlers
            tabsContainer.querySelectorAll('.nominal-tab-btn').forEach(btn => {
                btn.addEventListener('click', () => {
                    tabsContainer.querySelectorAll('.nominal-tab-btn').forEach(b => b.classList.remove('active'));
                    btn.classList.add('active');
                    const cat = btn.getAttribute('data-cat');
                    renderFilteredProducts(cat);
                });
            });

            // Initialize 3D dynamic tilt interaction for product cards
            const initProduct3DTilt = () => {
                const cards = document.querySelectorAll('.product-card');
                cards.forEach(card => {
                    card.addEventListener('mousemove', (e) => {
                        const rect = card.getBoundingClientRect();
                        const x = e.clientX - rect.left; 
                        const y = e.clientY - rect.top;  
                        const xc = rect.width / 2;
                        const yc = rect.height / 2;
                        const dx = x - xc;
                        const dy = y - yc;

                        const rotX = -(dy / yc) * 12; 
                        const rotY = (dx / xc) * 12;

                        const isSelected = card.classList.contains('selected');
                        const borderCol = 'var(--primary)';
                        const shadowGlow = isSelected ? '0 10px 25px rgba(139, 92, 246, 0.4), 0 0 15px var(--primary-glow)' : '0 10px 25px rgba(139, 92, 246, 0.25), 0 0 10px var(--primary-glow)';

                        card.style.transform = `perspective(800px) rotateX(${rotX}deg) rotateY(${rotY}deg) scale3d(1.04, 1.04, 1.04)`;
                        card.style.borderColor = borderCol;
                        card.style.boxShadow = shadowGlow;
                        card.style.zIndex = '5';
                    });

                    card.style.transformStyle = 'preserve-3d';
                    card.style.transition = 'transform 0.15s ease-out, border-color var(--transition-normal), box-shadow var(--transition-normal), z-index var(--transition-normal)';

                    card.addEventListener('mouseleave', () => {
                        const isSelected = card.classList.contains('selected');
                        card.style.transform = 'perspective(800px) rotateX(0deg) rotateY(0deg) scale3d(1, 1, 1)';
                        card.style.borderColor = isSelected ? 'var(--primary)' : 'var(--border-color)';
                        card.style.boxShadow = isSelected ? 'var(--shadow-glow)' : '';
                        card.style.zIndex = '';
                    });
                });
            };

            initProduct3DTilt();
        }
        
        // ----------------------------------------------------
        // 3. DYNAMIC PAYMENTS ACCORDION & PRICE CALCULATION
        // ----------------------------------------------------
        const renderPayments = () => {
            if (!selectedProduct) return;

            // Check logged in user points balance
            const session = window.getSession();
            let userPoints = 0;
            if (session) {
                const userObj = window.dbService.getUserByUsername(session.username);
                userPoints = userObj ? userObj.points : 0;
            }
            
            // Render user points box if logged in
            if (session && userPoints > 0) {
                pointsContainer.style.display = 'block';
                pointsContainer.innerHTML = `
                    <div class="points-use-box">
                        <div class="points-use-left">
                            <span class="points-use-title">Gunakan Poin Belanja</span>
                            <span class="points-use-desc">Poin Anda: <strong>${userPoints.toLocaleString('id-ID')} Pts</strong> (1 Pts = Rp 1)</span>
                        </div>
                        <label class="toggle-switch">
                            <input type="checkbox" id="toggle-use-points" ${usePoints ? 'checked' : ''}>
                            <span class="slider-switch"></span>
                        </label>
                    </div>
                `;
                
                document.getElementById('toggle-use-points').addEventListener('change', (e) => {
                    usePoints = e.target.checked;
                    renderPayments(); // Redraw prices with points calculation
                    validateForm();
                });
            } else {
                pointsContainer.style.display = 'none';
            }
            
            // Group payment methods by type
            const groups = {
                ewallet: { name: 'E-Wallet (OVO, Dana, LinkAja, QRIS)', items: [] },
                va: { name: 'Virtual Account (Transfer VA Otomatis)', items: [] },
                retail: { name: 'Gerai Retail (Alfamart / Indomaret)', items: [] }
            };
            
            paymentMethods.forEach(pm => {
                let targetType = pm.type;
                if (targetType === 'qris') targetType = 'ewallet';
                if (groups[targetType]) {
                    groups[targetType].items.push(pm);
                }
            });
            
            let accordionHtml = '<div class="payment-accordion">';
            
            for (const type in groups) {
                const group = groups[type];
                if (group.items.length === 0) continue;
                
                accordionHtml += `
                    <div class="payment-group-header">
                        <span>${group.name}</span>
                    </div>
                    <div class="payment-group-content">
                `;
                
                group.items.forEach(pm => {
                    // Calculate price with fee
                    let feeAmount = 0;
                    if (pm.feeType === 'percent') {
                        feeAmount = selectedProduct.price * (pm.feeValue / 100);
                    } else if (pm.feeType === 'flat') {
                        feeAmount = pm.feeValue;
                    }
                    
                    const totalPrice = selectedProduct.price + feeAmount;
                    const discountAmount = usePoints ? Math.min(userPoints, totalPrice) : 0;
                    const finalPrice = Math.max(0, totalPrice - discountAmount);
                    
                    const isSelected = selectedPayment && selectedPayment.id === pm.id;
                    
                    accordionHtml += `
                        <div class="payment-card payment-item ${isSelected ? 'selected' : ''}" data-pm-id="${pm.id}">
                            <div class="payment-left">
                                <div class="payment-logo-wrapper">
                                    <span class="payment-logo-text">${pm.code}</span>
                                </div>
                                <div class="payment-info-text">
                                    <div class="payment-name">${pm.name}</div>
                                    <div class="payment-meta">${pm.info}</div>
                                </div>
                            </div>
                            <div class="payment-right">
                                <div class="payment-price">${window.formatRupiah(finalPrice)}</div>
                                ${discountAmount > 0 ? `<div style="font-size:10px; color:var(--success); font-weight:700;">Potong ${discountAmount.toLocaleString('id-ID')} Pts</div>` : ''}
                            </div>
                        </div>
                    `;
                });
                
                accordionHtml += '</div>';
            }
            
            accordionHtml += '</div>';
            paymentsContainer.innerHTML = accordionHtml;
            
            // Add click listeners to payment items
            document.querySelectorAll('.payment-item').forEach(item => {
                item.addEventListener('click', () => {
                    document.querySelectorAll('.payment-item').forEach(i => i.classList.remove('selected'));
                    item.classList.add('selected');
                    
                    const pmId = item.getAttribute('data-pm-id');
                    selectedPayment = paymentMethods.find(p => p.id === pmId);
                    
                    recalculateVoucherDiscount();
                    validateForm();
                });
            });
        };
        
        // Helper: Show a premium glassmorphic warning pop-up
        const showWarningModal = (message) => {
            let warningModal = document.getElementById('warning-modal');
            if (!warningModal) {
                warningModal = document.createElement('div');
                warningModal.id = 'warning-modal';
                warningModal.className = 'modal-overlay';
                warningModal.style.zIndex = '2000'; // Make sure it is above everything
                warningModal.innerHTML = `
                    <div class="card-glass modal-card" style="max-width: 400px; text-align: center; padding: 32px; border-color: rgba(245, 158, 11, 0.3);">
                        <i data-lucide="alert-triangle" style="width: 48px; height: 48px; color: var(--warning); margin: 0 auto 16px auto; filter: drop-shadow(0 0 8px rgba(245, 158, 11, 0.4));"></i>
                        <h3 style="font-size: 20px; font-weight: 800; margin-bottom: 12px; color: var(--text-primary);">Peringatan</h3>
                        <p id="warning-modal-message" style="color: var(--text-secondary); font-size: 14px; line-height: 1.6; margin-bottom: 24px;"></p>
                        <button class="btn-grad" id="btn-warning-ok" style="width: 100%; margin: 0; padding: 12px;">Mengerti</button>
                    </div>
                `;
                document.body.appendChild(warningModal);
                
                document.getElementById('btn-warning-ok').onclick = () => {
                    warningModal.classList.remove('active');
                };
                warningModal.onclick = (e) => {
                    if (e.target === warningModal) warningModal.classList.remove('active');
                };
            }
            
            document.getElementById('warning-modal-message').textContent = message;
            warningModal.classList.add('active');
            if (window.lucide) window.lucide.createIcons();
        };

        // ----------------------------------------------------
        // 4. FORM VALIDATION & PHONE PREFIX CHECK
        // ----------------------------------------------------
        const validateForm = () => {
            const gameInputs = document.querySelectorAll('.game-input');
            let allInputsFilled = true;
            
            gameInputs.forEach(input => {
                if (!input.value.trim()) {
                    allInputsFilled = false;
                }
            });

            // Prefix validation for Pulsa category
            if (game.category === 'pulsa') {
                const phoneInput = document.getElementById('input-phone');
                if (phoneInput) {
                    const phoneVal = normalizePhoneNumber(phoneInput.value.trim());
                    const providerPrefixes = {
                        'xl': ['0817', '0818', '0819', '0859', '0877', '0878'],
                        'axis': ['0831', '0832', '0833', '0838'],
                        'byu': ['0851'],
                        'telkomsel': ['0811', '0812', '0813', '0821', '0822', '0823', '0852', '0853', '0851'],
                        'smartfren': ['0881', '0882', '0883', '0884', '0885', '0886', '0887', '0888', '0889'],
                        'indosat': ['0815', '0816', '0855', '0856', '0857', '0858']
                    };
                    
                    const prefixes = providerPrefixes[game.slug] || [];
                    const isValidPrefix = prefixes.some(prefix => phoneVal.startsWith(prefix));
                    
                    let errorEl = document.getElementById('phone-validation-error');
                    if (!errorEl) {
                        errorEl = document.createElement('p');
                        errorEl.id = 'phone-validation-error';
                        errorEl.style.fontSize = '11px';
                        errorEl.style.marginTop = '4px';
                        phoneInput.parentNode.appendChild(errorEl);
                    }
                    
                    if (phoneVal.length >= 4) {
                        if (!isValidPrefix) {
                            allInputsFilled = false;
                            errorEl.style.color = 'var(--danger)';
                            errorEl.textContent = `Nomor HP tidak sesuai dengan provider ${game.name}. Gunakan prefix yang benar!`;
                        } else {
                            errorEl.style.color = 'var(--success)';
                            errorEl.textContent = `✓ Nomor HP sesuai dengan provider ${game.name}.`;
                        }
                    } else {
                        errorEl.textContent = '';
                    }
                }
            }
            
            // Update Wizard Steps Highlight
            const ws1 = document.getElementById('wizard-step-1');
            const ws2 = document.getElementById('wizard-step-2');
            const ws3 = document.getElementById('wizard-step-3');
            const ws4 = document.getElementById('wizard-step-4');

            if (ws1) ws1.classList.toggle('active', true);
            if (ws2) ws2.classList.toggle('active', allInputsFilled);
            if (ws3) ws3.classList.toggle('active', allInputsFilled && selectedProduct !== null);
            if (ws4) ws4.classList.toggle('active', allInputsFilled && selectedProduct !== null && selectedPayment !== null);

            // Update real-time summary
            updateCheckoutSummary();
        };
        
        fieldsContainer.addEventListener('input', validateForm);
        fieldsContainer.addEventListener('change', validateForm);
        whatsappInput.addEventListener('input', validateForm);
        
        const btnShowIdGuide = document.getElementById('btn-show-id-guide');
        if (btnShowIdGuide) {
            btnShowIdGuide.addEventListener('click', () => {
                showWarningModal(this.getGameInstructions(game.slug));
            });
        }
        
        // ----------------------------------------------------
        // 5. SUBMIT ORDER & CHECKOUT MODAL
        // ----------------------------------------------------
        submitBtn.addEventListener('click', () => {
            // 1. Check if product is selected
            if (!selectedProduct) {
                showWarningModal("Harap pilih nominal top-up terlebih dahulu!");
                return;
            }
            
            // 2. Check if payment method is selected
            if (!selectedPayment) {
                showWarningModal("Harap pilih metode pembayaran terlebih dahulu!");
                return;
            }
            
            // 3. Check if all dynamic game fields are filled
            const gameInputs = document.querySelectorAll('.game-input');
            let missingFieldLabel = '';
            for (let input of gameInputs) {
                if (!input.value.trim()) {
                    const labelEl = input.parentNode.querySelector('label');
                    missingFieldLabel = labelEl ? labelEl.textContent : 'Data Akun';
                    break;
                }
            }
            if (missingFieldLabel) {
                showWarningModal(`Harap isi kolom [${missingFieldLabel}] terlebih dahulu!`);
                return;
            }
            
            // 4. Check if phone prefix is valid (for pulsa category)
            if (game.category === 'pulsa') {
                const phoneInput = document.getElementById('input-phone');
                if (phoneInput) {
                    const phoneVal = normalizePhoneNumber(phoneInput.value.trim());
                    const providerPrefixes = {
                        'xl': ['0817', '0818', '0819', '0859', '0877', '0878'],
                        'axis': ['0831', '0832', '0833', '0838'],
                        'byu': ['0851'],
                        'telkomsel': ['0811', '0812', '0813', '0821', '0822', '0823', '0852', '0853', '0851'],
                        'smartfren': ['0881', '0882', '0883', '0884', '0885', '0886', '0887', '0888', '0889'],
                        'indosat': ['0815', '0816', '0855', '0856', '0857', '0858']
                    };
                    const prefixes = providerPrefixes[game.slug] || [];
                    const isValidPrefix = prefixes.some(prefix => phoneVal.startsWith(prefix));
                    if (!isValidPrefix) {
                        showWarningModal(`Nomor HP yang Anda masukkan tidak sesuai dengan provider ${game.name}!`);
                        return;
                    }
                }
            }
            
            // 5. Check if WhatsApp is filled and valid
            if (whatsappInput.value.trim().length < 9) {
                showWarningModal("Harap masukkan nomor WhatsApp yang valid (minimal 9 digit) untuk menerima rincian transaksi!");
                return;
            }
            
            // Get session points
            const session = window.getSession();
            let userPoints = 0;
            if (session) {
                const userObj = window.dbService.getUserByUsername(session.username);
                userPoints = userObj ? userObj.points : 0;
            }

            // Collect account input details
            const accountData = {};
            game.fields.forEach(f => {
                const el = document.getElementById(`input-${f.id}`);
                if (el) {
                    accountData[f.id] = el.value.trim();
                }
            });
            
            let accountTargetStr = '';
            if (game.slug === 'mobile-legends') {
                accountTargetStr = `${accountData.userId} (${accountData.zoneId})`;
            } else if (game.slug === 'genshin-impact') {
                accountTargetStr = `${accountData.userId} [Server: ${accountData.server}]`;
            } else {
                accountTargetStr = Object.values(accountData).join(' / ');
            }
            
            // Calculate prices
            let feeAmount = 0;
            if (selectedPayment.feeType === 'percent') {
                feeAmount = selectedProduct.price * (selectedPayment.feeValue / 100);
            } else if (selectedPayment.feeType === 'flat') {
                feeAmount = selectedPayment.feeValue;
            }
            
            const baseTotal = selectedProduct.price + feeAmount;
            const pointsToUse = usePoints ? Math.min(userPoints, baseTotal) : 0;
            
            // Earn points: 1% of base price
            const pointsEarned = Math.round(selectedProduct.price * 0.01);
            
            // Open modal in LOADING state
            modalOverlay.classList.add('active');
            modalLoader.style.display = 'flex';
            modalContent.style.display = 'none';
            
            // Verification check simulator
            setTimeout(() => {
                modalLoader.style.display = 'none';
                modalContent.style.display = 'block';
                
                const firstPart = ["Gamer", "Player", "Pro", "Zaki", "Sultan", "Legends", "Fighter"];
                const secondPart = ["Topup", "Santuy", "GGWP", "Store", "MVP", "Noob", "Gacor"];
                const mockNickname = `${firstPart[Math.floor(Math.random()*firstPart.length)]}_${secondPart[Math.floor(Math.random()*secondPart.length)]}`;
                
                // Show dynamic verification detail based on Category
                let targetLabel = 'Data Target';
                if (game.category === 'pulsa') targetLabel = 'Nomor HP';
                else if (game.category === 'voucher') targetLabel = 'Email/Kontak Penerima';
  
                const updateModalDisplay = () => {
                    const currentFinalTotal = Math.max(0, baseTotal - pointsToUse - voucherDiscount);
                    
                    modalTable.innerHTML = `
                        <div class="modal-details-row">
                            <div class="modal-details-label">Kategori / Item</div>
                            <div class="modal-details-val">${window.sanitizeHTML(game.name)}</div>
                        </div>
                        <div class="modal-details-row">
                            <div class="modal-details-label">${targetLabel}</div>
                            <div class="modal-details-val" style="font-family: monospace; color: var(--primary);">${window.sanitizeHTML(accountTargetStr)}</div>
                        </div>
                        ${game.category !== 'pulsa' && game.category !== 'voucher' ? `
                        <div class="modal-details-row" style="background: rgba(16, 185, 129, 0.05);">
                            <div class="modal-details-label" style="color: var(--success); font-weight:700;">Nickname Akun</div>
                            <div class="modal-details-val" style="color: var(--success); font-weight:700;">${window.sanitizeHTML(mockNickname)} (Verified)</div>
                        </div>` : ''}
                        <div class="modal-details-row">
                            <div class="modal-details-label">Produk</div>
                            <div class="modal-details-val">${window.sanitizeHTML(selectedProduct.name)}</div>
                        </div>
                        <div class="modal-details-row">
                            <div class="modal-details-label">Harga</div>
                            <div class="modal-details-val">${window.formatRupiah(selectedProduct.price)}</div>
                        </div>
                        <div class="modal-details-row">
                            <div class="modal-details-label">Biaya Admin</div>
                            <div class="modal-details-val">${window.formatRupiah(feeAmount)}</div>
                        </div>
                        ${pointsToUse > 0 ? `
                        <div class="modal-details-row" style="color: var(--success); background: rgba(16, 185, 129, 0.03);">
                            <div class="modal-details-label">Potongan Poin</div>
                            <div class="modal-details-val">- ${window.formatRupiah(pointsToUse)}</div>
                        </div>` : ''}
                        ${activeVoucher ? `
                        <div class="modal-details-row" style="color: var(--success); background: rgba(16, 185, 129, 0.05);">
                            <div class="modal-details-label">Voucher (${activeVoucher.code})</div>
                            <div class="modal-details-val">- ${window.formatRupiah(voucherDiscount)}</div>
                        </div>` : ''}
                        <div class="modal-details-row modal-details-total">
                            <div class="modal-details-label" style="color: var(--secondary);">Total Bayar</div>
                            <div class="modal-details-val">${window.formatRupiah(currentFinalTotal)}</div>
                        </div>
                        ${session ? `
                        <div class="modal-details-row" style="background: rgba(6, 182, 212, 0.05);">
                            <div class="modal-details-label" style="color: var(--secondary); font-weight:700;">Cashback Didapat</div>
                            <div class="modal-details-val" style="color: var(--secondary); font-weight:700;">+ ${pointsEarned.toLocaleString('id-ID')} Pts (1%)</div>
                        </div>` : ''}
                    `;
                };

                // Populate checkout table initial
                updateModalDisplay();
                
                // Add voucher section to modal if not already present
                let voucherSection = modalContent.querySelector('.modal-voucher-box');
                if (!voucherSection) {
                    voucherSection = document.createElement('div');
                    voucherSection.className = 'modal-voucher-box';
                    voucherSection.style.marginTop = '16px';
                    voucherSection.style.padding = '12px';
                    voucherSection.style.border = '1px solid var(--border-color)';
                    voucherSection.style.borderRadius = 'var(--radius-md)';
                    voucherSection.style.background = 'rgba(255, 255, 255, 0.02)';
                    
                    // Insert before the button container
                    const btnContainer = modalContent.querySelector('.modal-actions');
                    modalContent.insertBefore(voucherSection, btnContainer);
                }

                voucherSection.innerHTML = `
                    <div style="font-size: 13px; font-weight: 700; margin-bottom: 8px; color: var(--text-primary);">Punya Kode Voucher?</div>
                    <div style="display: flex; gap: 8px;">
                        <input type="text" id="modal-voucher-input" class="form-input" placeholder="Masukkan kode voucher" style="padding: 8px 12px; font-size: 13px; text-transform: uppercase; border-color: rgba(139, 92, 246, 0.3);">
                        <button id="modal-voucher-apply-btn" class="btn-grad" style="padding: 8px 16px; font-size: 13px; margin: 0; white-space: nowrap; height: auto;">Pakai</button>
                    </div>
                    <div id="modal-voucher-message" style="font-size: 11px; margin-top: 6px; display: none; font-weight: 600;"></div>
                `;

                const voucherInput = document.getElementById('modal-voucher-input');
                const voucherApplyBtn = document.getElementById('modal-voucher-apply-btn');
                const voucherMsg = document.getElementById('modal-voucher-message');

                // Pre-fill if voucher is already applied on main page
                if (activeVoucher) {
                    voucherInput.value = activeVoucher.code;
                    voucherMsg.style.display = 'block';
                    voucherMsg.style.color = 'var(--success)';
                    voucherMsg.textContent = `Voucher berhasil digunakan! Potongan ${window.formatRupiah(voucherDiscount)}`;
                }

                voucherApplyBtn.onclick = () => {
                    const code = voucherInput.value.trim();
                    if (!code) {
                        voucherMsg.style.display = 'block';
                        voucherMsg.style.color = 'var(--danger)';
                        voucherMsg.textContent = 'Masukkan kode voucher terlebih dahulu!';
                        return;
                    }

                    // Release old voucher usage in DB first
                    if (activeVoucher) {
                        activeVoucher.usageCount = Math.max(0, activeVoucher.usageCount - 1);
                        window.dbService.saveVoucher(activeVoucher);
                    }

                    const checkResult = window.dbService.checkVoucher(code);
                    if (checkResult.success) {
                        activeVoucher = checkResult.voucher;
                        
                        // Immediately increment usage count in DB
                        activeVoucher.usageCount += 1;
                        window.dbService.saveVoucher(activeVoucher);

                        recalculateVoucherDiscount();
                        
                        voucherMsg.style.display = 'block';
                        voucherMsg.style.color = 'var(--success)';
                        voucherMsg.textContent = `Voucher berhasil digunakan! Potongan ${window.formatRupiah(voucherDiscount)}`;
                        
                        // Sync back to main page input
                        if (mainVoucherInput) {
                            mainVoucherInput.value = activeVoucher.code;
                        }
                        if (mainVoucherMsg) {
                            mainVoucherMsg.style.display = 'block';
                            mainVoucherMsg.style.color = 'var(--success)';
                            mainVoucherMsg.textContent = `Voucher berhasil digunakan! Potongan ${window.formatRupiah(voucherDiscount)}`;
                        }
                        
                        updateModalDisplay();
                        updateCheckoutSummary();
                    } else {
                        activeVoucher = null;
                        voucherDiscount = 0;
                        voucherMsg.style.display = 'block';
                        voucherMsg.style.color = 'var(--danger)';
                        voucherMsg.textContent = checkResult.message;
                        
                        // Sync back to main page input
                        if (mainVoucherInput) {
                            mainVoucherInput.value = '';
                        }
                        if (mainVoucherMsg) {
                            mainVoucherMsg.style.display = 'none';
                        }
                        
                        updateModalDisplay();
                        updateCheckoutSummary();
                    }
                };

                // Confirm action
                modalConfirm.onclick = () => {
                    const currentFinalTotal = Math.max(0, baseTotal - pointsToUse - voucherDiscount);
                    
                    // Voucher is already incremented in DB, so we just proceed to create transaction
                    const tx = window.dbService.createTransaction({
                        gameId: game.id,
                        gameName: game.name,
                        accountData: accountData,
                        productId: selectedProduct.id,
                        productName: selectedProduct.name,
                        basePrice: selectedProduct.price,
                        adminFee: feeAmount,
                        totalAmount: currentFinalTotal,
                        pointsUsed: pointsToUse,
                        pointsEarned: pointsEarned,
                        voucherCode: activeVoucher ? activeVoucher.code : null,
                        discountAmount: voucherDiscount,
                        username: session ? session.username : null,
                        paymentMethodId: selectedPayment.id,
                        paymentMethodName: selectedPayment.name,
                        paymentMethodCode: selectedPayment.code,
                        paymentMethodType: selectedPayment.type,
                        whatsapp: whatsappInput.value.trim()
                    });
                    
                    // Reset local active voucher reference so closeModal doesn't decrement it (since transaction succeeded)
                    activeVoucher = null;
                    voucherDiscount = 0;

                    modalOverlay.classList.remove('active');
                    window.location.hash = `#invoice/${tx.invoiceId}`;
                };
                
            }, 1200);
        });
        
        const closeModal = () => {
            // Decrement usage count of the applied voucher since they cancelled the purchase/modal
            if (activeVoucher) {
                activeVoucher.usageCount = Math.max(0, activeVoucher.usageCount - 1);
                window.dbService.saveVoucher(activeVoucher);
                
                // Reset state
                activeVoucher = null;
                voucherDiscount = 0;
                
                // Reset main page inputs
                if (mainVoucherInput) mainVoucherInput.value = '';
                if (mainVoucherMsg) {
                    mainVoucherMsg.style.display = 'none';
                    mainVoucherMsg.textContent = '';
                }
                
                updateCheckoutSummary();
            }
            modalOverlay.classList.remove('active');
        };

        modalClose.addEventListener('click', closeModal);
        modalCancel.addEventListener('click', closeModal);
        modalOverlay.addEventListener('click', (e) => {
            if (e.target === modalOverlay) closeModal();
        });
        
        if (window.lucide) {
            window.lucide.createIcons();
        }
    }
};

window.detailView = detailView;
