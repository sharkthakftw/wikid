// ==UserScript==
// @name         open Wikipedia in wikid
// @namespace    https://github.com/sharkthakftw/wikid
// @version      1.0
// @description  Open Wikipedia articles or links in wikid via wikid:// protocol
// @match        *://*.wikipedia.org/wiki/*
// @match        *://*.wikipedia.org/w/index.php*
// @grant        none
// ==/UserScript==

(function () {
    'use strict';

    const openInWikid = (url) => {
        window.location.href = 'wikid://' + url;
    };

    // remove this if you don't want the button
    const btn = document.createElement('button');
    btn.textContent = 'wikid';
    btn.title = 'Open in wikid (Alt+W)';
    Object.assign(btn.style, {
        position: 'fixed',
        bottom: '16px',
        right: '16px',
        zIndex: '99999',
        padding: '6px 12px',
        borderRadius: '6px',
        border: '2px solid #2a2b2f',
        background: '#1a1b1f',
        color: '#c75465',
        fontFamily: 'monospace',
        fontSize: '12px',
        fontWeight: 'bold',
        cursor: 'pointer',
    });
    btn.addEventListener('click', () => openInWikid(window.location.href));
    document.body.appendChild(btn);

    document.addEventListener('keydown', (e) => {
        if (e.altKey && e.key.toLowerCase() === 'w') {
            e.preventDefault();
            openInWikid(window.location.href);
        }
    });

    document.addEventListener('click', (e) => {
        if (!e.altKey || !e.shiftKey) return;
        const link = e.target.closest('a[href]');
        if (!link) return;
        const href = link.href;
        if (href.includes('wikipedia.org/wiki/') || href.includes('wikipedia.org/w/index.php')) {
            e.preventDefault();
            openInWikid(href);
        }
    }, true);
})();
