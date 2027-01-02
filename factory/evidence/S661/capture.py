"""Capture S661 built-page evidence at phone and desktop widths."""
from pathlib import Path
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
MOCK = """
const key='8h4k2m9xv6c1r5n3j7y0p2b8d4f6g9s1a3l5e7u0i2o4t3w7q5zd';
const other='q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7';
const rating=key+'/rating',ranking=key+'/ranking',triage=key+'/triage';
const longSubject='rating#rating.item:'+key+'/bridge';
const k=(id,name)=>id+'#'+name;
const own='entry frame include item pair pin prefer prior ranking tier worklist'.split(' ').map(x=>k(ranking,'ranking.'+x));
const rows=[
 {identity:rating,'declared-reads':[k(rating,'rating.cell')],'declared-writes':[k(rating,'rating.rating')],'approved-reads':[k(rating,'rating.cell')],'approved-writes':[k(rating,'rating.rating')]},
 {identity:ranking,'declared-reads':[...own,k(rating,'rating.cell'),k(rating,'rating.rating')],'declared-writes':own,'approved-reads':[],'approved-writes':[]},
 {identity:other+'/ranking','declared-reads':[k(ranking,'ranking.prefer')],'declared-writes':[],'approved-reads':[],'approved-writes':[]},
 {identity:triage,'declared-reads':[k(triage,'triage.item')],'declared-writes':[k(triage,'triage.item')],'approved-reads':[k(triage,'triage.item')],'approved-writes':[k(triage,'triage.item')]}
];
const drafts=[
 {id:'a:31',space:'default',subject:longSubject,kind:k(rating,'rating.rating'),value:[25],basis:'assessment',author:'self',voice:'agent:'+rating,prov:{capability:rating,source:'triage: rating scores@1'},seq:31,state:'draft'},
 {id:'a:32',space:'default',subject:'item:2',kind:k(ranking,'ranking.prior'),value:[7],basis:'opinion',author:'self',voice:'agent:'+ranking+'/reviewer/careful',prov:{capability:ranking,source:'review'},seq:32,state:'draft'}
];
let changed=()=>{};
window.changeRequest=()=>{rows[1]['declared-reads'].push(k(ranking,'ranking.new'));changed({type:'changed'});};
window.watane={on:handler=>{changed=handler},call:async(name,args)=>{
 if(name==='api.drafts')return{ok:drafts};
 if(name==='owner.draft-dates')return{ok:[{id:'a:31','drafted-at':1798457100000,'replaces-self':true},{id:'a:32','drafted-at':null,'replaces-self':false}]};
 if(name==='owner.access')return{ok:rows};
 if(name==='owner.self-identity')return{ok:key+'/attitudes'};
 if(name==='owner.self-state-access')return{ok:[triage]};
 if(name==='api.roles')return{ok:[{identity:ranking,name:'reviewer',profile:'careful',worklist:k(ranking,'ranking.worklist'),'item-kind':k(ranking,'ranking.item'),'output-kind':k(ranking,'ranking.prior'),basis:'opinion',mode:'draft',enabled:true}]};
 if(name==='api.get')return{ok:{title:args.id===longSubject?'Repair bridge · Impact':'Restore lights'}};
 if(name==='api.current')return{ok:[{id:'a:30',space:'default',subject:longSubject,kind:k(rating,'rating.rating'),author:'self',voice:'self',basis:'assessment',value:[20],seq:30,state:'stated',prov:{capability:'page',source:'page'}},{id:'a:29',space:'default',subject:'item:2',kind:k(ranking,'ranking.prior'),author:'self',voice:'agent:'+ranking+'/for:'+triage,basis:'opinion',value:[4],seq:29,state:'stated',prov:{capability:ranking,source:'direct'}}]};
 return{ok:[]};
}};
"""

with sync_playwright() as playwright:
    browser = playwright.chromium.launch(headless=True, executable_path="/usr/bin/chromium", args=["--no-sandbox"])
    for width in (375, 1280):
        page = browser.new_page(viewport={"width": width, "height": 900}, device_scale_factor=1)
        page.route("**/watane.js", lambda route: route.fulfill(status=200, content_type="text/javascript", body=""))
        page.add_init_script(MOCK)
        page.goto("http://127.0.0.1:4173/?space=default&mod=8h4k2m9xv6c1r5n3j7y0p2b8d4f6g9s1a3l5e7u0i2o4t3w7q5zd%2Frating")
        page.locator("#draft-list article").first.wait_for()
        page.locator(".attitude-list article").first.wait_for()
        ranking_cards = page.locator('section[aria-labelledby="access-title"] article[data-identity$="/ranking"]')
        assert ranking_cards.count() == 2
        assert 'Same publisher as Attitudes' in ranking_cards.nth(0).inner_text()
        assert 'Another publisher' in ranking_cards.nth(1).inner_text()
        assert '8h4k2m9xv6c1r5n3j7y0p2b8d4f6g9s1a3l5e7u0i2o4t3w7q5zd/ranking' in ranking_cards.nth(0).inner_text()
        assert 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7/ranking' in ranking_cards.nth(1).inner_text()
        ranking_cards.nth(1).locator('summary', has_text='Full names').click()
        assert ranking_cards.nth(1).locator('.full code').first.inner_text() == 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7/ranking'
        ranking_cards.nth(1).locator('summary', has_text='Full names').click()
        page.locator('#draft-list .draft-value > summary').first.click()
        page.screenshot(path=str(HERE / f"page-{width}.png"), full_page=True)
        for label, selector in (("access", 'section[aria-labelledby="access-title"]'), ("drafts", '#draft-list'), ("roles", 'section[aria-labelledby="roles-title"]'), ("voice", '.attitude-list')):
            page.locator(selector).screenshot(path=str(HERE / f"{label}-{width}.png"))
        page.locator('.kit-node[data-node$="ranking.prior"]').first.click()
        page.locator('.node-detail .kit-table-scroll').screenshot(path=str(HERE / f"kit-voice-{width}.png"))
        if page.evaluate("document.documentElement.scrollWidth > innerWidth"):
            raise RuntimeError(f"page overflows at {width}px")
        if any('8h4k2m9xv6c1r5n3j7y0p2b8d4f6g9s1a3l5e7u0i2o4t3w7q5zd' in line for line in page.locator('.attitude-list .author-line').all_text_contents()):
            raise RuntimeError(f"statement line shows a full publisher key at {width}px")
        page.evaluate('window.changeRequest()')
        ranking_cards.nth(0).get_by_text('This request changed', exact=False).wait_for()
        page.locator('section[aria-labelledby="access-title"]').screenshot(path=str(HERE / f"access-changed-{width}.png"))
        if page.evaluate("document.documentElement.scrollWidth > innerWidth"):
            raise RuntimeError(f"changed page overflows at {width}px")
        page.close()
    browser.close()
