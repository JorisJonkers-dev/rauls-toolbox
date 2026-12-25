// SPDX-License-Identifier: GPL-3.0-only
import { createApp } from 'vue'
import { readSite, SITE } from './data'
import SiteApp from './SiteApp.vue'
import '../ui/tokens.css'
import '../ui/base.css'
import './site.css'

createApp(SiteApp).provide(SITE, readSite(document)).mount('#site')
