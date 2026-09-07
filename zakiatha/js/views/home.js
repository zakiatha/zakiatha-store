// js/views/home.js
// Home View - Displays Hero Banner with Live HUD feed, Search, Categories, and PC/Mobile Game Catalog

const homeView = {
    // High-quality custom inline SVGs for game and reseller logos
    logos: {
        'mobile-legends.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <path d="M12 2L3 7v6c0 5.5 3.8 10.7 9 12 5.2-1.3 9-6.5 9-12V7l-9-5z" fill="url(#ml-grad)" stroke="#f59e0b" stroke-width="1"/>
                <path d="M12 6v12M8 10h8M9 14h6" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round"/>
                <defs>
                    <linearGradient id="ml-grad" x1="3" y1="2" x2="21" y2="23" gradientUnits="userSpaceOnUse">
                        <stop offset="0%" stop-color="#b45309"/>
                        <stop offset="50%" stop-color="#d97706"/>
                        <stop offset="100%" stop-color="#78350f"/>
                    </linearGradient>
                </defs>
            </svg>`,
        'free-fire.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <path d="M17.657 16.657L13.414 20.9a1.998 1.998 0 01-2.827 0l-4.244-4.243a8 8 0 1111.314 0z" fill="url(#ff-grad)"/>
                <path d="M15 11a3 3 0 11-6 0 3 3 0 016 0z" fill="#ffffff" opacity="0.8"/>
                <defs>
                    <linearGradient id="ff-grad" x1="6" y1="4" x2="18" y2="22" gradientUnits="userSpaceOnUse">
                        <stop offset="0%" stop-color="#ea580c"/>
                        <stop offset="100%" stop-color="#dc2626"/>
                    </linearGradient>
                </defs>
            </svg>`,
        'pubg-mobile.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="16" height="16" x="4" y="4" rx="2" fill="url(#pubg-grad)" stroke="#ca8a04" stroke-width="1.5"/>
                <path d="M9 9h6v6H9V9z" fill="#ffffff" opacity="0.9"/>
                <path d="M4 10h16M10 4v16" stroke="#ca8a04" stroke-width="1" stroke-dasharray="2 2"/>
                <defs>
                    <linearGradient id="pubg-grad" x1="4" y1="4" x2="20" y2="20" gradientUnits="userSpaceOnUse">
                        <stop offset="0%" stop-color="#1e293b"/>
                        <stop offset="100%" stop-color="#0f172a"/>
                    </linearGradient>
                </defs>
            </svg>`,
        'valorant.svg': `
            <svg width="48" height="48" viewBox="0 0 100 100" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="100" height="100" rx="20" fill="#111827"/>
                <path d="M50 15L25 35V75L50 85L75 75V35L50 15Z" stroke="#ef4444" stroke-width="4" stroke-linejoin="round"/>
                <path d="M38 42L50 30L62 42M38 58L50 70L62 58" stroke="#ef4444" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>`,
        'genshin-impact.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <path d="M12 2l2.5 7.5L22 12l-7.5 2.5L12 22l-2.5-7.5L2 12l7.5-2.5L12 2z" fill="url(#gen-grad)" stroke="#06b6d4" stroke-width="1"/>
                <circle cx="12" cy="12" r="2" fill="#ffffff"/>
                <defs>
                    <linearGradient id="gen-grad" x1="2" y1="2" x2="22" y2="22" gradientUnits="userSpaceOnUse">
                        <stop offset="0%" stop-color="#06b6d4"/>
                        <stop offset="50%" stop-color="#0891b2"/>
                        <stop offset="100%" stop-color="#0e7490"/>
                    </linearGradient>
                </defs>
            </svg>`,
        'steam.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <path d="M12 2C6.477 2 2 6.477 2 12s4.477 10 10 10 10-4.477 10-10S17.523 2 12 2zm1.889 13.778l-3.38 1.408a2.53 2.53 0 01-3.14-1.258l-2.73-4.72a.507.507 0 01.328-.737l5.228-.93a4.56 4.56 0 015.659 2.268l1.41 2.443a2.534 2.534 0 01-3.375 1.526zm-1.89-6.388c-.988 0-1.789-.8-1.789-1.789s.801-1.79 1.79-1.79c.988 0 1.788.801 1.788 1.79s-.8 1.789-1.789 1.789z" fill="url(#steam-grad)"/>
                <defs>
                    <linearGradient id="steam-grad" x1="2" y1="2" x2="22" y2="22" gradientUnits="userSpaceOnUse">
                        <stop offset="0%" stop-color="#0284c7"/>
                        <stop offset="100%" stop-color="#1e3a8a"/>
                    </linearGradient>
                </defs>
            </svg>`,
        'xl.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#00529C"/>
                <path d="M12 14L22 24L12 34" stroke="#FFF" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
                <path d="M36 14L26 24L36 34" stroke="#FFCC00" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>`,
        'axis.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#800080"/>
                <ellipse cx="24" cy="24" rx="12" ry="12" fill="#FF1493"/>
                <circle cx="24" cy="24" r="6" fill="#FFF"/>
            </svg>`,
        'byu.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#00E5FF"/>
                <text x="24" y="30" font-family="sans-serif" font-size="18" font-weight="900" fill="#002D3B" text-anchor="middle">by.u</text>
            </svg>`,
        'telkomsel.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#E60000"/>
                <path d="M14 14L34 24L14 34Z" fill="#FFF"/>
                <path d="M22 20L34 24L22 28Z" fill="#CCCCCC"/>
            </svg>`,
        'smartfren.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#FF007F"/>
                <path d="M16 16H32V32H16V16Z" fill="#FFF" opacity="0.9"/>
                <circle cx="24" cy="24" r="5" fill="#FF007F"/>
            </svg>`,
        'indosat.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#FFCC00"/>
                <path d="M14 24C14 18.48 18.48 14 24 14C29.52 14 34 18.48 34 24C34 29.52 29.52 34 24 34C18.48 34 14 29.52 14 24Z" fill="#E60000"/>
                <path d="M24 18C20.69 18 18 20.69 18 24C18 27.31 20.69 30 24 30C27.31 30 30 27.31 30 24C30 20.69 27.31 18 24 18Z" fill="#FFCC00"/>
            </svg>`,
        'googleplay.svg': `
            <svg width="48" height="48" viewBox="0 0 48 48" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="48" height="48" rx="24" fill="#1e293b"/>
                <path d="M14 12V36L34 24L14 12Z" fill="url(#gp-triangle)"/>
                <defs>
                    <linearGradient id="gp-triangle" x1="14" y1="12" x2="34" y2="36" gradientUnits="userSpaceOnUse">
                        <stop offset="0%" stop-color="#00C9FF"/>
                        <stop offset="50%" stop-color="#92FE9D"/>
                        <stop offset="100%" stop-color="#FC466B"/>
                    </linearGradient>
                </defs>
            </svg>`,
        'shopeepay.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="24" height="24" rx="12" fill="#ee4d2d"/>
                <path d="M7 8h10v8H7V8zm2 2v4h6v-4H9z" fill="#ffffff"/>
                <path d="M11 11h2v2h-2v-2z" fill="#ee4d2d"/>
            </svg>`,
        'dana.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="24" height="24" rx="12" fill="#108ee9"/>
                <path d="M6 10h12v4H6v-4z" fill="#ffffff"/>
                <path d="M9 12h6v1h-6v-1z" fill="#108ee9"/>
            </svg>`,
        'gopay.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="24" height="24" rx="12" fill="#00aed6"/>
                <circle cx="12" cy="12" r="4" fill="#ffffff"/>
            </svg>`,
        'ovo.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="24" height="24" rx="12" fill="#4c2a86"/>
                <circle cx="12" cy="12" r="5" stroke="#ffffff" stroke-width="2"/>
            </svg>`,
        'grabpay.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="24" height="24" rx="12" fill="#00b14f"/>
                <path d="M8 8h8c1.1 0 2 .9 2 2v4c0 1.1-.9 2-2 2H8c-1.1 0-2-.9-2-2v-4c0-1.1.9-2 2-2z" fill="#ffffff"/>
                <path d="M10 10v4m4-4v4" stroke="#00b14f" stroke-width="2"/>
            </svg>`,
        'sakuku.svg': `
            <svg width="48" height="48" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
                <rect width="24" height="24" rx="12" fill="#1e3a8a"/>
                <path d="M7 7h10v10H7V7z" fill="#f59e0b"/>
                <path d="M9 9h6v6H9V9z" fill="#ffffff"/>
            </svg>`
    },

    // Cleanup any lingering canvas
    cleanupEffects: function() {
        const canvas = document.getElementById('matrix-canvas');
        if (canvas) canvas.remove();
        if (window.matrixAnimId) {
            cancelAnimationFrame(window.matrixAnimId);
            window.matrixAnimId = null;
        }
    },

    // Render function
    render: function(container) {
        let activeCategory = 'all';
        let searchQuery = '';
        
        // Load games from DB
        const games = window.dbService.getGames();

        // Static simulated transaction feed data
        const transactionMocks = [
            { user: 'Budi***', item: 'Diamond MLBB', amount: '86 Diamonds', status: 'SUCCESS' },
            { user: 'Lutfi***', item: 'Pulsa Telkomsel', amount: 'Rp 50.000', status: 'SUCCESS' },
            { user: 'Sultan***', item: 'Steam Wallet', amount: 'IDR 120.000', status: 'SUCCESS' },
            { user: 'Rian***', item: 'Free Fire', amount: '355 Diamonds', status: 'SUCCESS' },
            { user: 'Zaki***', item: 'Valorant Points', amount: '1375 Points', status: 'SUCCESS' },
            { user: 'Gamer***', item: 'Pulsa XL', amount: 'Rp 100.000', status: 'SUCCESS' },
            { user: 'Dewi***', item: 'Google Play Gift Card', amount: 'Rp 50.000', status: 'SUCCESS' }
        ];

        // Double array to create smooth seamless marquee loop
        const marqueeFeed = [...transactionMocks, ...transactionMocks];

        container.innerHTML = `
            <!-- Live Transaction Feed -->
            <div class="hud-panel">
                <div class="hud-feed-container">
                    <div class="hud-feed-track">
                        ${marqueeFeed.map(tx => `
                            <div class="hud-feed-item success">
                                <span class="hud-feed-dot"></span>
                                <span style="color: var(--text-primary); font-weight: 600;">${tx.user}</span>
                                <span style="color: var(--text-secondary);">transaksi</span>
                                <span style="color: var(--text-primary); font-weight: 700;">${tx.item} (${tx.amount})</span>
                                <span class="badge status-success" style="font-size: 9px; padding: 2px 6px;">Berhasil</span>
                            </div>
                        `).join('')}
                    </div>
                </div>
            </div>

            <!-- Hero Carousel -->
            <section class="hero-carousel" style="position: relative; width: 100%; border-radius: var(--radius-lg); overflow: hidden; border: 1px solid var(--border-color); background: var(--bg-surface-elevated); box-shadow: var(--shadow-md); height: 360px;">
                <div class="hero-track" id="hero-carousel-track" style="display: flex; width: 100%; height: 100%; transition: transform 0.6s cubic-bezier(0.16, 1, 0.3, 1);">
                    
                    <!-- Slide 1: Mobile Legends -->
                    <a href="#game/mobile-legends" class="hero-slide" style="flex: 0 0 100%; width: 100%; height: 100%; position: relative; display: block; text-decoration: none;">
                        <img src="img/mobilelgendsbangbang.jpg" alt="Mobile Legends Banner" class="hero-bg" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0.25; z-index: 1; transition: transform 0.5s ease;">
                        <div class="hero-overlay" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; background: linear-gradient(90deg, rgba(9, 13, 22, 0.95) 30%, rgba(9, 13, 22, 0.4) 100%); z-index: 2;"></div>
                        <div class="hero-content" style="position: relative; z-index: 3; max-width: 580px; padding: 48px; display: flex; flex-direction: column; justify-content: center; height: 100%;">
                            <div style="margin-bottom: 12px;">
                                <span class="badge" style="font-weight: 700; padding: 4px 10px; font-size: 11px; letter-spacing: 0.5px; background: rgba(99, 102, 241, 0.15); color: #818cf8; border: 1px solid rgba(99, 102, 241, 0.3);">MOBILE LEGENDS</span>
                            </div>
                            <h1 style="font-size: clamp(26px, 3.5vw, 38px); font-family: var(--font-heading); font-weight: 800; margin-bottom: 14px; line-height: 1.2; color: #ffffff;">Isi Diamond MLBB Instan</h1>
                            <p style="font-size: 14px; line-height: 1.6; color: var(--text-secondary); margin-bottom: 22px;">
                                Top-up Diamond Mobile Legends: Bang Bang langsung masuk. Pilih nominal, masukkan User ID, dan bayar dengan metode favorit Anda.
                            </p>
                            <span class="btn-primary" style="border-radius: var(--radius-md); width: fit-content; display: inline-flex; align-items: center; gap: 8px; padding: 10px 20px; font-weight: 600; font-size: 14px;">
                                <i data-lucide="zap" style="width: 16px; height: 16px;"></i>
                                <span>Top Up Sekarang</span>
                            </span>
                        </div>
                    </a>

                    <!-- Slide 2: Free Fire -->
                    <a href="#game/free-fire" class="hero-slide" style="flex: 0 0 100%; width: 100%; height: 100%; position: relative; display: block; text-decoration: none;">
                        <img src="img/freefire.jpg" alt="Free Fire Banner" class="hero-bg" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0.25; z-index: 1; transition: transform 0.5s ease;">
                        <div class="hero-overlay" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; background: linear-gradient(90deg, rgba(9, 13, 22, 0.95) 30%, rgba(9, 13, 22, 0.4) 100%); z-index: 2;"></div>
                        <div class="hero-content" style="position: relative; z-index: 3; max-width: 580px; padding: 48px; display: flex; flex-direction: column; justify-content: center; height: 100%;">
                            <div style="margin-bottom: 12px;">
                                <span class="badge" style="font-weight: 700; padding: 4px 10px; font-size: 11px; letter-spacing: 0.5px; background: rgba(249, 115, 22, 0.15); color: #fb923c; border: 1px solid rgba(249, 115, 22, 0.3);">FREE FIRE</span>
                            </div>
                            <h1 style="font-size: clamp(26px, 3.5vw, 38px); font-family: var(--font-heading); font-weight: 800; margin-bottom: 14px; line-height: 1.2; color: #ffffff;">Top Up Free Fire Otomatis</h1>
                            <p style="font-size: 14px; line-height: 1.6; color: var(--text-secondary); margin-bottom: 22px;">
                                Cukup masukkan Player ID Free Fire Anda, pilih nominal Diamond, dan dapatkan harga promo langsung aktif 24 jam.
                            </p>
                            <span class="btn-primary" style="border-radius: var(--radius-md); width: fit-content; display: inline-flex; align-items: center; gap: 8px; padding: 10px 20px; font-weight: 600; font-size: 14px;">
                                <i data-lucide="zap" style="width: 16px; height: 16px;"></i>
                                <span>Top Up Sekarang</span>
                            </span>
                        </div>
                    </a>

                    <!-- Slide 3: Valorant -->
                    <a href="#game/valorant" class="hero-slide" style="flex: 0 0 100%; width: 100%; height: 100%; position: relative; display: block; text-decoration: none;">
                        <img src="img/valorant.jpg" alt="Valorant Banner" class="hero-bg" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0.25; z-index: 1; transition: transform 0.5s ease;">
                        <div class="hero-overlay" style="position: absolute; top: 0; left: 0; width: 100%; height: 100%; background: linear-gradient(90deg, rgba(9, 13, 22, 0.95) 30%, rgba(9, 13, 22, 0.4) 100%); z-index: 2;"></div>
                        <div class="hero-content" style="position: relative; z-index: 3; max-width: 580px; padding: 48px; display: flex; flex-direction: column; justify-content: center; height: 100%;">
                            <div style="margin-bottom: 12px;">
                                <span class="badge" style="font-weight: 700; padding: 4px 10px; font-size: 11px; letter-spacing: 0.5px; background: rgba(239, 68, 68, 0.15); color: #f87171; border: 1px solid rgba(239, 68, 68, 0.3);">VALORANT</span>
                            </div>
                            <h1 style="font-size: clamp(26px, 3.5vw, 38px); font-family: var(--font-heading); font-weight: 800; margin-bottom: 14px; line-height: 1.2; color: #ffffff;">Beli Valorant Points</h1>
                            <p style="font-size: 14px; line-height: 1.6; color: var(--text-secondary); margin-bottom: 22px;">
                                Masukkan Riot ID beserta Tagline, pilih nominal VP, dan saldo VP akan langsung dikirim ke akun Riot Games Anda.
                            </p>
                            <span class="btn-primary" style="border-radius: var(--radius-md); width: fit-content; display: inline-flex; align-items: center; gap: 8px; padding: 10px 20px; font-weight: 600; font-size: 14px;">
                                <i data-lucide="zap" style="width: 16px; height: 16px;"></i>
                                <span>Top Up Sekarang</span>
                            </span>
                        </div>
                    </a>

                </div>

                <!-- Navigation Arrows -->
                <button id="hero-prev" class="slide-arrow prev" style="left: 16px; width: 40px; height: 40px; border-radius: 50%;" aria-label="Sebelumnya">
                    <i data-lucide="chevron-left" style="width: 20px; height: 20px;"></i>
                </button>
                <button id="hero-next" class="slide-arrow next" style="right: 16px; width: 40px; height: 40px; border-radius: 50%;" aria-label="Selanjutnya">
                    <i data-lucide="chevron-right" style="width: 20px; height: 20px;"></i>
                </button>

                <!-- Navigation Dots -->
                <div class="hero-dots" style="position: absolute; bottom: 20px; left: 50%; transform: translateX(-50%); display: flex; gap: 8px; z-index: 10;">
                    <div class="hero-dot active" data-index="0" style="width: 8px; height: 8px; border-radius: 50%; background: rgba(255,255,255,0.4); cursor: pointer; transition: all 0.3s ease;"></div>
                    <div class="hero-dot" data-index="1" style="width: 8px; height: 8px; border-radius: 50%; background: rgba(255,255,255,0.4); cursor: pointer; transition: all 0.3s ease;"></div>
                    <div class="hero-dot" data-index="2" style="width: 8px; height: 8px; border-radius: 50%; background: rgba(255,255,255,0.4); cursor: pointer; transition: all 0.3s ease;"></div>
                </div>
            </section>
            
            <!-- Search and Cyber Category Selector -->
            <section class="search-filter-bar" style="background: rgba(15, 19, 34, 0.4); border: 1px solid var(--border-color); padding: 20px; border-radius: var(--radius-md); backdrop-filter: blur(10px);">
                <div class="search-box">
                    <i data-lucide="search" class="search-icon" style="width: 20px; height: 20px; color: var(--primary);"></i>
                    <input type="text" id="game-search" class="form-input" placeholder="Cari game, pulsa, atau voucher..." style="border-color: rgba(139, 92, 246, 0.3);">
                </div>
                
                <div class="category-tabs">
                    <button class="tab-btn active" data-category="all">Semua Kategori</button>
                    <button class="tab-btn" data-category="mobile">📱 Game Mobile</button>
                    <button class="tab-btn" data-category="pc">💻 Game PC</button>
                    <button class="tab-btn" data-category="voucher">🎫 Voucher Game</button>
                    <button class="tab-btn" data-category="pulsa">📞 Isi Pulsa</button>
                    <button class="tab-btn" data-category="ewallet">💳 E-Wallet</button>
                </div>
            </section>
            
            <!-- Catalog Sections (Separate categories visually) -->
            <section id="catalog-section" style="margin-top: 40px;">
                <div id="no-games-found" style="display: none; text-align: center; padding: 48px; color: var(--text-secondary);">
                    <i data-lucide="frown" style="width: 48px; height: 48px; margin-bottom: 12px; color: var(--text-muted);"></i>
                    <p>Item tidak dapat ditemukan.</p>
                </div>

                <div id="games-categories-container">
                    <!-- Dynamic categories lists populated here -->
                </div>
            </section>
        `;
        
        const searchInput = document.getElementById('game-search');
        const tabButtons = document.querySelectorAll('.tab-btn');
        const gamesCategoriesContainer = document.getElementById('games-categories-container');
        const noGamesFound = document.getElementById('no-games-found');
        
        // Define rendering groups
        const renderGroups = () => {
            gamesCategoriesContainer.innerHTML = '';
            
            // Map category IDs to titles
            const categoryGroups = [
                { key: 'mobile', title: '📱 Game Mobile', desc: 'Isi Diamond, Token, dan Crystal game mobile favorit Anda secara instan.' },
                { key: 'pc', title: '💻 Game PC', desc: 'Top-up Points & Wallet Game PC terbaik dengan harga paling miring.' },
                { key: 'voucher', title: '🎫 Voucher Digital', desc: 'Beli Kode Voucher Google Play, Steam Wallet secara aman.' },
                { key: 'pulsa', title: '📞 Isi Pulsa', desc: 'Isi ulang pulsa XL, Axis, By.U, Telkomsel, Smartfren, Indosat otomatis 24 Jam.' },
                { key: 'ewallet', title: '💳 E-Wallet', desc: 'Top up saldo digital ShopeePay, DANA, GoPay, OVO, GrabPay, dan SakuKu Anda.' }
            ];

            let totalRendered = 0;

            categoryGroups.forEach(group => {
                // If filtering specific category, skip others
                if (activeCategory !== 'all' && activeCategory !== group.key) return;

                // Filter games belonging to this group and matching search query
                const matchedGames = games.filter(g => 
                    g.category === group.key && 
                    g.name.toLowerCase().includes(searchQuery.toLowerCase())
                );

                if (matchedGames.length === 0) return;

                totalRendered += matchedGames.length;

                // Create header and grid container
                const section = document.createElement('div');
                section.className = 'category-section fade-slide-in';

                section.innerHTML = `
                    <div style="margin-bottom: 20px;">
                        <h2 class="game-grid-section-title gradient-text">${group.title}</h2>
                        <p style="font-size: 13px; color: var(--text-secondary); margin-top: 4px; padding-left: 12px;">${group.desc}</p>
                    </div>
                    <div class="game-grid-container">
                        <button class="slide-arrow prev disabled" data-category="${group.key}" aria-label="Sebelumnya">
                            <i data-lucide="chevron-left" style="width: 24px; height: 24px;"></i>
                        </button>
                        <div class="game-grid" id="grid-${group.key}">
                            ${matchedGames.map((game, idx) => {
                                let logoHtml = '';
                                if (game.logo && (game.logo.endsWith('.jpg') || game.logo.endsWith('.png') || game.logo.endsWith('.jpeg') || game.logo.endsWith('.webp'))) {
                                    logoHtml = `<img src="img/${game.logo}" alt="${game.name}" style="width:48px; height:48px; border-radius:50%; object-fit:cover; display:block;">`;
                                } else {
                                    logoHtml = this.logos[game.logo] || `<div style="width:48px; height:48px; background:var(--primary); border-radius:50%; display:flex; align-items:center; justify-content:center; font-weight:800;">${game.name.substring(0,2)}</div>`;
                                }
                                
                                const prods = window.dbService.getProducts(game.id);
                                let minPrice = 0;
                                if (prods && prods.length > 0) {
                                    minPrice = Math.min(...prods.map(p => p.price));
                                }

                                const delay = (idx * 0.05).toFixed(2);
                                return `
                                    <div class="game-card-wrapper stagger-card" style="animation-delay: ${delay}s;">
                                        <a href="#game/${game.slug}" class="game-card" data-slug="${game.slug}">
                                            <div class="game-card-img-wrapper">
                                                <img src="${game.banner}" alt="${game.name}" class="game-card-img" loading="lazy">
                                            </div>
                                            <div class="game-card-overlay"></div>
                                            
                                            <div class="game-card-logo-badge" style="position: absolute; top: 12px; left: 12px; z-index: 3; background: var(--bg-surface-elevated); padding: 6px; border-radius: 50%; border: 1px solid var(--border-color); display: flex; align-items: center; justify-content: center; box-shadow: var(--shadow-sm);">
                                                ${logoHtml}
                                            </div>
                                            
                                            <div class="game-card-info">
                                                <h3 class="game-card-title">${game.name}</h3>
                                                <div style="display: flex; justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 4px;">
                                                    <span class="game-card-category" style="color: var(--secondary);">${game.category === 'mobile' ? 'Mobile' : game.category === 'pc' ? 'PC' : game.category === 'voucher' ? 'Voucher' : game.category === 'ewallet' ? 'E-Wallet' : 'Isi Pulsa'}</span>
                                                    ${minPrice > 0 ? `<span style="font-size: 10px; color: var(--success); font-weight: 700; background: rgba(16, 185, 129, 0.15); padding: 2px 6px; border-radius: 4px; border: 1px solid rgba(16, 185, 129, 0.3);">Mulai ${window.formatRupiah(minPrice)}</span>` : ''}
                                                </div>
                                            </div>
                                        </a>
                                    </div>
                                `;
                            }).join('')}
                        </div>
                        <button class="slide-arrow next" data-category="${group.key}" aria-label="Selanjutnya">
                            <i data-lucide="chevron-right" style="width: 24px; height: 24px;"></i>
                        </button>
                    </div>
                    <div class="slider-dots" id="dots-${group.key}"></div>
                `;

                gamesCategoriesContainer.appendChild(section);
            });

            if (totalRendered === 0) {
                noGamesFound.style.display = 'block';
            } else {
                noGamesFound.style.display = 'none';
            }

            // Click listener for cards
            document.querySelectorAll('.game-card').forEach(card => {
                card.addEventListener('click', () => {
                    const slug = card.getAttribute('data-slug');
                    window.location.hash = `#game/${slug}`;
                });
            });

            // Initialize hero carousel
            initHeroCarousel();

            // Initialize sliders
            initSliders();
        };

        // Hero Carousel Logic
        const initHeroCarousel = () => {
            const track = document.getElementById('hero-carousel-track');
            const slides = document.querySelectorAll('.hero-slide');
            const dots = document.querySelectorAll('.hero-dot');
            const prevBtn = document.getElementById('hero-prev');
            const nextBtn = document.getElementById('hero-next');
            if (!track || slides.length === 0) return;

            let currentIndex = 0;
            let slideInterval;

            const updateHeroSlide = (index) => {
                currentIndex = (index + slides.length) % slides.length;
                track.style.transform = `translateX(-${currentIndex * 100}%)`;
                
                // Update dots
                dots.forEach((dot, idx) => {
                    if (idx === currentIndex) {
                        dot.classList.add('active');
                    } else {
                        dot.classList.remove('active');
                    }
                });
            };

            const nextSlide = () => {
                updateHeroSlide(currentIndex + 1);
            };

            const prevSlide = () => {
                updateHeroSlide(currentIndex - 1);
            };

            const startAutoPlay = () => {
                stopAutoPlay();
                slideInterval = setInterval(nextSlide, 5000); // 5 seconds
            };

            const stopAutoPlay = () => {
                if (slideInterval) clearInterval(slideInterval);
            };

            // Event listeners
            if (prevBtn) {
                prevBtn.addEventListener('click', (e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    prevSlide();
                    startAutoPlay();
                });
            }

            if (nextBtn) {
                nextBtn.addEventListener('click', (e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    nextSlide();
                    startAutoPlay();
                });
            }

            dots.forEach((dot, idx) => {
                dot.addEventListener('click', (e) => {
                    e.preventDefault();
                    e.stopPropagation();
                    updateHeroSlide(idx);
                    startAutoPlay();
                });
            });

            // Start autoplay
            startAutoPlay();

            // Pause on hover
            track.addEventListener('mouseenter', stopAutoPlay);
            track.addEventListener('mouseleave', startAutoPlay);
        };

        // Carousel Controller logic
        const initSliders = () => {
            const containers = document.querySelectorAll('.game-grid-container');
            containers.forEach(container => {
                const grid = container.querySelector('.game-grid');
                const btnPrev = container.querySelector('.slide-arrow.prev');
                const btnNext = container.querySelector('.slide-arrow.next');
                const catKey = btnPrev.getAttribute('data-category');
                const dotsContainer = document.getElementById(`dots-${catKey}`);
                
                if (!grid || !btnPrev || !btnNext || !dotsContainer) return;
                
                // Calculate dots and buttons state
                const updateSliderUI = () => {
                    const scrollLeft = grid.scrollLeft;
                    const maxScrollLeft = grid.scrollWidth - grid.clientWidth;
                    
                    // Update buttons
                    if (scrollLeft <= 5) {
                        btnPrev.classList.add('disabled');
                    } else {
                        btnPrev.classList.remove('disabled');
                    }
                    
                    if (scrollLeft >= maxScrollLeft - 5) {
                        btnNext.classList.add('disabled');
                    } else {
                        btnNext.classList.remove('disabled');
                    }
                    
                    // Update dots
                    const cardWidth = grid.querySelector('.game-card-wrapper')?.clientWidth || 1;
                    const activeIndex = Math.round(scrollLeft / cardWidth);
                    
                    dotsContainer.querySelectorAll('.slider-dot').forEach((dot, idx) => {
                        if (idx === activeIndex) {
                            dot.classList.add('active');
                        } else {
                            dot.classList.remove('active');
                        }
                    });
                };

                // Generate dots dynamically
                const cards = grid.querySelectorAll('.game-card-wrapper');
                const cardsPerView = Math.round(grid.clientWidth / (cards[0]?.clientWidth || 1)) || 1;
                const dotsCount = Math.max(1, cards.length - cardsPerView + 1);
                
                dotsContainer.innerHTML = '';
                // Only show dots if there are items to scroll
                if (cards.length > cardsPerView) {
                    for (let i = 0; i < dotsCount; i++) {
                        const dot = document.createElement('div');
                        dot.className = `slider-dot ${i === 0 ? 'active' : ''}`;
                        dot.addEventListener('click', () => {
                            const cardWidth = cards[0].clientWidth;
                            grid.scrollTo({
                                left: i * cardWidth,
                                behavior: 'smooth'
                            });
                        });
                        dotsContainer.appendChild(dot);
                    }
                } else {
                    // Hide arrows if not scrollable
                    btnPrev.style.display = 'none';
                    btnNext.style.display = 'none';
                }
                
                // Click handlers
                btnPrev.addEventListener('click', () => {
                    const cardWidth = grid.querySelector('.game-card-wrapper')?.clientWidth || 200;
                    grid.scrollBy({
                        left: -cardWidth,
                        behavior: 'smooth'
                    });
                });
                
                btnNext.addEventListener('click', () => {
                    const cardWidth = grid.querySelector('.game-card-wrapper')?.clientWidth || 200;
                    grid.scrollBy({
                        left: cardWidth,
                        behavior: 'smooth'
                    });
                });
                
                // Scroll handler
                grid.removeEventListener('scroll', updateSliderUI);
                grid.addEventListener('scroll', updateSliderUI);
                
                // Initial call
                updateSliderUI();
            });
        };

        // Event listeners for search & tabs
        searchInput.addEventListener('input', (e) => {
            searchQuery = e.target.value;
            renderGroups();
        });

        tabButtons.forEach(btn => {
            btn.addEventListener('click', () => {
                tabButtons.forEach(b => b.classList.remove('active'));
                btn.classList.add('active');
                activeCategory = btn.getAttribute('data-category');
                renderGroups();
            });
        });

        // Clean up any lingering background canvas
        this.cleanupEffects();
        renderGroups();

        if (window.lucide) {
            window.lucide.createIcons();
        }
    }
};

window.homeView = homeView;
