//! Macroquad galactic navigation, built entirely from procedural pixels.
//!
//! Visual provenance: the user's original NASA-style face-on Milky Way
//! reference with fine radial/longitude stenciling, sparse blood-red
//! star speckles, and thick infrared-darkened Jenkins Swarm patches.
//! Neither the screenshot nor the user's artwork is rasterized into
//! the game. Both star field and moving blight texture regenerate from
//! fixed seeds and physically bounded world positions.
//!
//! Controls: mouse selects destination; Enter launches at 0.76c;
//! Space pause; Q/E calendar speed; ,/. jump +/- 1000 yr;
//! WASD/arrows pan, wheel/Z/X zoom, right drag pan, F focus wavefront,
//! C galactic center, O Orion; G galactic grid, L local sector stencils,
//! B toggle Blight; 1/2 encounters; Tab/3 return to overworld.
use crate::arcade_fx::{draw_arcade_panel, draw_synth_hud_bar, lerp_color};
use crate::campaigns::{build_campaign, campaign_initial_camera, CampaignId, CampaignProgress};
use crate::overworld::{
    self,Front,GalacticNavModel,MAP_EXTENT_LY,ORION_OUTBREAK,
    SectorStatus,SOL,WAYPOINTS,
};
use crate::pixel_sprites::{MonsterId,SpriteAtlas,ANIM_FRAMES};
use crate::synth_audio::AudioTelemetry;
use crate::V2;
use crate::strategy::{StrategicState,Project,Faction,TacticalKind,TacticalOutcome};
use crate::mission::MissionProfile;
use crate::guf_geometry;
use macroquad::prelude::*;
use std::f64::consts::{PI,TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverworldUiAction {
    OpenCampaigns,
    OpenBestiary,
    OpenMergerLab,
    LaunchIntercept,
    LaunchTidal,
    LaunchBoxing,
}

const TEX_SIZE:u16=1152;
const GALAXY_DIAMETER_LY:f64=2.0*MAP_EXTENT_LY;
const BG:Color=Color::new(0.005,0.007,0.017,1.0);
const BLUE:Color=Color::new(0.37,0.65,0.88,1.0);
const CYAN:Color=Color::new(0.43,0.86,0.94,1.0);
const GOLD:Color=Color::new(0.95,0.79,0.48,1.0);
const REDDIM:Color=Color::new(0.86,0.19,0.28,1.0);
const MAGENTA_UI:Color=Color::new(1.0,0.24,0.62,1.0);
const BONE:Color=Color::new(0.86,0.88,0.86,1.0);

#[derive(Clone,Copy)]
struct Random(u64);
impl Random {
    fn new(seed:u64)->Self{Self(seed)}
    fn next(&mut self)->u64 {
        self.0=self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut v=self.0;
        v=(v^(v>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
        v=(v^(v>>27)).wrapping_mul(0x94d049bb133111eb);
        v^(v>>31)
    }
    fn unit(&mut self)->f64 {
        ((self.next()>>11) as f64)/(1u64<<53) as f64
    }
    fn bell(&mut self)->f64{
        // Irwin-Hall, bounded and stable across platforms.
        (0..6).map(|_|self.unit()).sum::<f64>()-3.0
    }
}
fn tex_xy(p:V2)->(f64,f64){
    let n=TEX_SIZE as f64;
    (n*(p.x+MAP_EXTENT_LY)/GALAXY_DIAMETER_LY,
     n*(MAP_EXTENT_LY-p.y)/GALAXY_DIAMETER_LY)
}
fn set_rgb(image:&mut Image,x:i32,y:i32,rgb:[f32;3]){
    if x<0||y<0||x>=TEX_SIZE as i32||y>=TEX_SIZE as i32{return;}
    let i=(y as usize*TEX_SIZE as usize+x as usize)*4;
    for k in 0..3{
        image.bytes[i+k]=((image.bytes[i+k] as f32/255.0+
            rgb[k]).clamp(0.0,1.0)*255.0) as u8;
    }
}
fn point_glow(image:&mut Image,x:f64,y:f64,rgb:[f32;3],power:f32){
    let ix=x.round() as i32;
    let iy=y.round() as i32;
    set_rgb(image,ix,iy,[rgb[0]*power,rgb[1]*power,rgb[2]*power]);
    let fringe=0.16*power;
    for (dx,dy) in [(-1,0),(1,0),(0,-1),(0,1)]{
        set_rgb(image,ix+dx,iy+dy,[
            rgb[0]*fringe,rgb[1]*fringe,rgb[2]*fringe]);
    }
}
fn gaussian(rng:&mut Random)->f64{rng.bell()/1.15}
fn generate_galaxy()->Image {
    let size=TEX_SIZE as usize;
    let mut image=Image::gen_image_color(TEX_SIZE,TEX_SIZE,
        Color::new(0.003,0.004,0.010,1.0));
    // A diffuse, light-absorbing four-arm disk with a golden central
    // bulge and a tilted bar. No source image is embedded.
    for y in 0..size{
        let world_y=MAP_EXTENT_LY-
            y as f64*GALAXY_DIAMETER_LY/size as f64;
        for x in 0..size{
            let world_x=x as f64*GALAXY_DIAMETER_LY/size as f64-
                MAP_EXTENT_LY;
            let r=(world_x*world_x+world_y*world_y).sqrt();
            let theta=world_y.atan2(world_x);
            let disk=(-r/45_000.0).exp()*
                (1.0/(1.0+((r-52_000.0)/2600.0).exp()));
            let phase=theta-((r+1400.0)/6500.0).ln()/0.29_f64.tan()
                +0.11*(r/4200.0+0.4*theta).sin();
            // Broad, overlapping stellar clouds avoid the thin
            // vector-drawn spiral ribbons of the first prototype.
            let arm=(0.5+0.5*(4.0*phase).cos()).powi(2);
            let dust=(0.49*(world_x/2000.0).sin()+
                0.26*(world_y/1700.0).cos()+
                0.25*((world_x+world_y)/1100.0).sin()).abs();
            let barx=world_x*0.89+world_y*0.46;
            let bary=world_y*0.89-world_x*0.46;
            let bar=(-(barx/12_500.0).powi(2)-
                (bary/2900.0).powi(2)).exp();
            let core=(-(r/5000.0).powi(2)).exp();
            let dust_dark=1.0-0.46*dust*arm;
            let brightness=(disk*(0.70+1.18*arm)*dust_dark)
                .clamp(0.0,1.0) as f32;
            let warm=(0.45*core+0.23*bar).clamp(0.0,1.0) as f32;
            let idx=(y*size+x)*4;
            let channels=[
                0.009+0.18*brightness+0.56*warm,
                0.014+0.25*brightness+0.40*warm,
                0.027+0.34*brightness+0.23*warm,
            ];
            for k in 0..3{
                image.bytes[idx+k]=(255.0_f32*channels[k]
                    .min(1.0)) as u8;
            }
        }
    }
    let mut rng=Random::new(0xB11_9A1A_600D_1993);
    // Four logarithmic stellar arms and an independent diffuse population.
    for i in 0..70_000usize {
        let u=rng.unit().max(1e-9);
        let v=rng.unit().max(1e-9);
        let spiral=i%3!=0;
        let r=if i%13==0 {
            (-u.ln()).sqrt()*6100.0
        }else{
            ((-u.ln()-v.ln())*12_400.0).clamp(1000.0,52_000.0)
        };
        if r>DISK_VISUAL_RADIUS {continue;}
        let arm=(rng.next()%4) as f64;
        let theta=if spiral{
            ((r+1400.0)/6500.0).ln()/0.29_f64.tan()
                +arm*PI/2.0
                -0.11*(r/4200.0+arm*0.58).sin()
                +gaussian(&mut rng)*(0.18+460.0/r)
        }else{rng.unit()*TAU};
        let jitter=gaussian(&mut rng)*(150.0+0.006*r);
        let radius=(r+jitter).max(0.0);
        let pos=V2::from_angle(theta)*radius;
        let (tx,ty)=tex_xy(pos);
        let core=((-(r/9000.0).powi(2)).exp()) as f32;
        let bright=(rng.unit().powi(6)*0.41+0.08) as f32;
        let white=[0.72,0.81,1.0];
        let warm=[1.0,0.79,0.55];
        let tone=[
            white[0]*(1.0-core)+warm[0]*core,
            white[1]*(1.0-core)+warm[1]*core,
            white[2]*(1.0-core)+warm[2]*core,
        ];
        point_glow(&mut image,tx,ty,tone,bright);
        if i%97==0 {
            point_glow(&mut image,tx,ty,[0.74,0.89,1.0],0.45);
        }
    }
    image
}
const DISK_VISUAL_RADIUS:f64=54_000.0;
fn set_overlay(image:&mut Image,x:i32,y:i32,color:[u8;4]){
    if x<0||y<0||x>=TEX_SIZE as i32||y>=TEX_SIZE as i32{return;}
    let off=(y as usize*TEX_SIZE as usize+x as usize)*4;
    image.bytes[off..off+4].copy_from_slice(&color);
}
fn blight_image(front:Front,strategy:&StrategicState)->Image {
    let mut image=Image::gen_image_color(
        TEX_SIZE,TEX_SIZE,Color::new(0.0,0.0,0.0,0.0));
    if front.reach_ly()<5.0{return image;}
    let (cx,cy)=tex_xy(ORION_OUTBREAK);
    let pixel_radius=front.reach_ly()*
        TEX_SIZE as f64/GALAXY_DIAMETER_LY;
    let bound=pixel_radius.ceil() as i32+3;
    for py in (cy as i32-bound).max(0)..
        (cy as i32+bound+1).min(TEX_SIZE as i32) {
        for px in (cx as i32-bound).max(0)..
            (cx as i32+bound+1).min(TEX_SIZE as i32) {
            let w=V2::new(
                px as f64/TEX_SIZE as f64*GALAXY_DIAMETER_LY-
                    MAP_EXTENT_LY,
                MAP_EXTENT_LY-py as f64/TEX_SIZE as f64*
                    GALAXY_DIAMETER_LY);
            let delta=w-ORION_OUTBREAK;
            let r=delta.len();
            if r>=front.reach_ly() {continue;}
            let a=delta.y.atan2(delta.x);
            let local=front.sector_reach_ly(a);
            let grit=0.56*((px as f64*0.23).sin()*
                (py as f64*0.17).cos())+
                0.44*((px as f64*0.71+py as f64*0.47).sin());
            let edge=local-110.0*grit;
            let status=strategy.territory_status(w,front);
            // A captured Blight outpost may push a narrow occupied patch
            // beyond the historical resistance notch, within causality.
            let strategic_blight=strategy.systems.iter().any(|s|{
                s.owner==Faction::Blight &&
                (w-s.pos).len()<=(500.0+s.industry.max(0.0)*70.0+
                    s.defense.max(0.0)*50.0).clamp(300.0,1550.0)
            });
            if r>edge && !strategic_blight {continue;}
            if status==SectorStatus::Unaffected {continue;}
            if status==SectorStatus::Reclaimed{
                set_overlay(&mut image,px,py,[2,23,31,95]);
                continue;
            }
            if status==SectorStatus::Defended{
                set_overlay(&mut image,px,py,[9,10,24,110]);
                continue;
            }
            let dark=(210.0+27.0*grit as f32).clamp(130.0,246.0) as u8;
            let near=(r>local-450.0) as u8;
            let (red,green,blue)=if near>0{(25,3,6)}else{(4,3,7)};
            set_overlay(&mut image,px,py,[red,green,blue,dark]);
        }
    }
    let mut rng=Random::new(0xA11CE_313_1000);
    // Sparse red point sources suggest occupied stars; they are visibly
    // stellar speckles on closer inspection, never solid red paint.
    for _ in 0..1_050 {
        let theta=rng.unit()*TAU;
        let achieved=front.sector_reach_ly(theta);
        let radius=achieved*(rng.unit().sqrt()*0.99);
        let point=ORION_OUTBREAK+V2::from_angle(theta)*radius;
        let status=strategy.territory_status(point,front);
        if status!=SectorStatus::Held&&
            status!=SectorStatus::Contested{continue;}
        let (x,y)=tex_xy(point);
        let brightness=rng.unit();
        let tone=if brightness>0.965{
            [218,32,26,237]
        }else if brightness>0.62{
            [138,15,21,205]
        }else{
            [70,7,15,165]
        };
        set_overlay(&mut image,x.round() as i32,y.round() as i32,tone);
        if brightness>0.992 {
            for (dx,dy) in [(-1,0),(1,0),(0,-1),(0,1)]{
                set_overlay(&mut image,
                    x.round() as i32+dx,y.round() as i32+dy,
                    [90,13,20,160]);
            }
        }
    }
    // Directional Jenkins corridors end BEFORE their local front;
    // the 0.10c causal boundary is a hard spatial invariant.
    for lane in 0..15 {
        let theta=lane as f64*TAU/15.0+0.17;
        let local=front.sector_reach_ly(theta);
        let mut r=320.0;
        while r+180.0<local {
            let bend=0.055*(r/950.0+lane as f64).sin()*
                (r/local).clamp(0.0,1.0);
            let point=ORION_OUTBREAK+
                V2::from_angle(theta+bend)*r;
            if matches!(front.status(point),
                SectorStatus::Held|SectorStatus::Contested){
                let (x,y)=tex_xy(point);
                if rng.unit()>0.75{
                    set_overlay(&mut image,x as i32,y as i32,
                        [114,12,20,189]);
                }
            }
            r+=105.0;
        }
    }
    image
}
fn translucent(c:Color,alpha:f32)->Color{
    Color::new(c.r,c.g,c.b,alpha)
}
fn draw_dashed_circle(p:Vec2,r:f32,tone:Color,strokes:usize){
    if r<=2.0{return;}
    for i in 0..strokes{
        if i%4>=2{continue;}
        let a=i as f32*std::f32::consts::TAU/strokes as f32;
        let b=(i+1) as f32*std::f32::consts::TAU/strokes as f32;
        draw_line(p.x+a.cos()*r,p.y+a.sin()*r,
            p.x+b.cos()*r,p.y+b.sin()*r,
            0.85,tone);
    }
}
fn shadow_text(label:&str,x:f32,y:f32,size:f32,c:Color){
    draw_text(label,x+1.0,y+2.0,size,Color::new(0.0,0.0,0.0,0.94));
    draw_text(label,x,y,size,c);
}
pub struct OverworldNav {
    pub model:GalacticNavModel,
    pub strategy:StrategicState,
    pub campaign_id:CampaignId,
    pub campaign:CampaignProgress,
    strategy_visible:bool,
    center:V2,
    zoom:f32,
    base:Texture2D,
    blight:Texture2D,
    last_front_bucket:i64,
    last_territory_revision:u64,
    grid:bool,
    local_grid:bool,
    show_blight:bool,
    show_help:bool,
    selected:Option<V2>,
    selected_name:Option<&'static str>,
    dragging:Option<Vec2>,
    encounter_notice:Option<String>,
    convoy_origin:Option<usize>,
    pending_ui_action:Option<OverworldUiAction>,
    follow_ship:bool,
    ui_time_s:f32,
    last_click_site:Option<(usize,f32)>,
}
impl Default for OverworldNav{
    fn default()->Self{Self::new()}
}
impl OverworldNav{
    pub fn new()->Self{
        let base=Texture2D::from_image(&generate_galaxy());
        let strategy=StrategicState::default();
        let blight=Texture2D::from_image(
            &blight_image(Front::new(100_000.0),&strategy));
        base.set_filter(FilterMode::Linear);
        blight.set_filter(FilterMode::Linear);
        let model=GalacticNavModel::default();
        Self{
            center:model.position,
            model,
            strategy,
            campaign_id:CampaignId::WickerDynasty,
            campaign:CampaignProgress::new(CampaignId::WickerDynasty),
            strategy_visible:true,
            zoom:2.65,base,blight,
            last_front_bucket:100,last_territory_revision:0,
            grid:true,local_grid:true,show_blight:true,
            show_help:false,selected:Some(SOL),
            selected_name:Some("SOL / ORION SPUR"),
            dragging:None,
            encounter_notice:Some("CLICK ANY STAR + ENTER (OR DOUBLE-CLICK) TO FLY AT 0.76c".into()),
            convoy_origin:None,
            pending_ui_action:None,
            follow_ship:true,
            ui_time_s:0.0,
            last_click_site:None,
        }
    }
    pub fn hero_sprite_and_name(&self) -> (MonsterId, &'static str, &'static str) {
        match self.campaign_id {
            CampaignId::WickerDynasty => (MonsterId::DrummerCruiser, "SS TAGOMI", "CAPT. WICKER"),
            CampaignId::HarrowingOfAmicus => (MonsterId::AlfonsoVishnu, "ALFONSO VISHNU", "SUPER-BORG"),
            CampaignId::PerseusGotterdammerung => (MonsterId::DrummerCruiser, "PERSEUS SPEAR", "TITAN VANGUARD"),
            CampaignId::WhiteDwarfShotgun => (MonsterId::SauronoidDragon, "FLEIK & TAGOMI", "KUIPER PATROL"),
            CampaignId::BigRippersEschaton => (MonsterId::AlfonsoVishnu, "GORDIAN RUNNER", "6 ARCHETYPES"),
        }
    }
    pub fn focus_ship(&mut self, zoom_level: f32) {
        self.center = self.model.position;
        self.zoom = zoom_level.clamp(0.8, 10.0);
        self.follow_ship = true;
    }
    pub fn load_campaign(&mut self, id: CampaignId) {
        let (nav, strat, prog) = build_campaign(id);
        let spec = id.spec();
        let (cam_center, cam_zoom) = campaign_initial_camera(id);
        self.model = nav;
        self.strategy = strat;
        self.campaign_id = id;
        self.campaign = prog;
        self.center = self.model.position;
        let _ = cam_center;
        self.zoom = cam_zoom.max(2.35);
        self.follow_ship = true;
        self.local_grid = true;
        self.selected = self.model.destination;
        let site = spec.start_site.min(WAYPOINTS.len() - 1);
        self.selected_name = Some(WAYPOINTS[site].name);
        self.convoy_origin = None;
        self.encounter_notice = Some(format!("CAMPAIGN: {} — DOUBLE-CLICK ANY STAR TO FLY", spec.title));
        self.last_front_bucket = -1;
        self.last_territory_revision = u64::MAX;
        self.refresh_occupation();
    }
    pub fn take_ui_action(&mut self) -> Option<OverworldUiAction> {
        self.pending_ui_action.take()
    }
    pub fn site_label(&self, idx: usize) -> &'static str {
        let base = self.strategy.systems.get(idx).map_or("SECTOR", |s| s.name);
        self.campaign_id.site_display_name(idx, base)
    }
    /// Region detail view: the 10-kly ring spans most of the viewport.
    /// Also used by the actual-frame screenshot regression.
    pub fn focus_frontier(&mut self){
        self.center=ORION_OUTBREAK;
        self.zoom=3.7;
        self.local_grid=true;
    }
    fn panel_width(&self)->f32{
        (screen_width()*0.25).clamp(290.0,342.0)
    }
    fn map_width(&self)->f32{
        (screen_width()-self.panel_width()).max(440.0)
    }
    fn focus_ship_button_rect(&self)->Rect{
        let mw=self.map_width();
        Rect::new((mw-426.0).max(346.0),46.0,104.0,24.0)
    }
    fn galaxy_view_button_rect(&self)->Rect{
        let mw=self.map_width();
        Rect::new((mw-316.0).max(456.0),46.0,108.0,24.0)
    }
    fn pause_clock_button_rect(&self)->Rect{
        let mw=self.map_width();
        Rect::new((mw-202.0).max(570.0),46.0,106.0,24.0)
    }
    fn briefing_buttons(&self)->(Rect,Rect,Rect,Rect){
        let x=20.0;
        let y=screen_height()-162.0;
        let w=(self.map_width()-40.0).max(350.0);
        let by=y+8.0;
        let fly_r=Rect::new(x+w-176.0,by,164.0,26.0);
        let rkm_r=Rect::new(x+w-316.0,by+34.0,102.0,24.0);
        let tid_r=Rect::new(x+w-208.0,by+34.0,96.0,24.0);
        let box_r=Rect::new(x+w-106.0,by+34.0,94.0,24.0);
        (fly_r,rkm_r,tid_r,box_r)
    }
    fn campaign_button_rect(&self)->Rect{
        let mw=self.map_width();
        Rect::new((mw-426.0).max(346.0),14.0,136.0,28.0)
    }
    fn bestiary_button_rect(&self)->Rect{
        let mw=self.map_width();
        Rect::new((mw-284.0).max(488.0),14.0,136.0,28.0)
    }
    fn merger_button_rect(&self)->Rect{
        let mw=self.map_width();
        Rect::new((mw-142.0).max(630.0),14.0,132.0,28.0)
    }
    fn viewport_center(&self)->Vec2{
        vec2(self.map_width()*0.5,screen_height()*0.5+10.0)
    }
    fn pixels_per_ly(&self)->f32 {
        let available=(self.map_width()*0.47)
            .min(screen_height()*0.47);
        (available/54_000.0)*self.zoom
    }
    fn world_to_screen(&self,w:V2)->Vec2{
        let p=self.viewport_center();
        let s=self.pixels_per_ly() as f64;
        vec2(p.x+((w.x-self.center.x)*s) as f32,
            p.y-((w.y-self.center.y)*s) as f32)
    }
    fn screen_to_world(&self,p:Vec2)->V2{
        let c=self.viewport_center();
        let s=self.pixels_per_ly() as f64;
        V2::new(self.center.x+(p.x-c.x) as f64/s,
            self.center.y-(p.y-c.y) as f64/s)
    }
    fn waypoint_at(&self,mouse:Vec2)->Option<usize>{
        WAYPOINTS.iter().enumerate().filter_map(|(i,w)|{
            let q=self.world_to_screen(w.pos);
            let d=(q-mouse).length();
            if d<14.0 {Some((i,d))}else{None}
        }).min_by(|a,b|a.1.total_cmp(&b.1)).map(|x|x.0)
    }
    pub fn selected_tactical_site(&self)->Option<usize>{
        // A committed campaign battle requires the player's ship to have
        // completed its relativistic navigation leg to the chosen system.
        // The 1/2 sandbox encounters remain playable anywhere.
        self.selected.and_then(|point|self.strategy.nearest(point,500.0))
            .filter(|&site|(self.model.position-self.strategy.systems[site].pos).len()<=500.0)
    }
    pub fn current_ship_site(&self)->Option<usize>{
        self.strategy.nearest(self.model.position,500.0)
    }
    pub fn selected_convoy_escort_site(&self)->Option<usize>{
        let selected=self.selected.and_then(|p|self.strategy.nearest(p,500.0));
        self.strategy.escortable_convoy_for(self.model.position,selected)
            .map(|(site,_)|site)
    }
    pub fn import_campaign(&mut self,nav:GalacticNavModel,strategy:StrategicState){
        self.model=nav;
        self.strategy=strategy;
        self.campaign_id=CampaignId::WickerDynasty;
        self.campaign=CampaignProgress::new(CampaignId::WickerDynasty);
        let _=self.campaign.evaluate(&self.strategy);
        self.convoy_origin=None;
        self.encounter_notice=None;
        self.selected=self.model.destination;
        self.selected_name=self.selected.and_then(|p|
            WAYPOINTS.iter().find(|w|(w.pos-p).len()<500.0).map(|w|w.name));
        self.last_front_bucket=-1;
        self.last_territory_revision=u64::MAX;
        self.refresh_occupation();
    }
    pub fn report_notice(&mut self,text:&str){
        self.encounter_notice=Some(text.into());
    }
    pub fn tactical_result(&mut self,site:usize,kind:TacticalKind,
        result:TacticalOutcome){
        self.encounter_notice=Some(match self.strategy.resolve_tactical(site,kind,result){
            Ok(message)=>message,Err(reason)=>reason.into(),
        });
        let news=self.campaign.evaluate(&self.strategy);
        if let Some(last)=news.last(){
            self.encounter_notice=Some(last.clone());
        }
        self.refresh_occupation();
    }
    pub fn boxing_result(&mut self,debrief:crate::morph_boxing::BoxingDebrief){
        let message=self.strategy.record_boxing_debrief(debrief);
        self.encounter_notice=Some(message);
        let news=self.campaign.evaluate(&self.strategy);
        if let Some(last)=news.last(){
            self.encounter_notice=Some(last.clone());
        }
        self.refresh_occupation();
    }
    fn refresh_occupation(&mut self){
        let bucket=(self.model.year/1_000.0).round() as i64;
        if bucket==self.last_front_bucket &&
            self.last_territory_revision==self.strategy.territory_revision{return;}
        let image=blight_image(self.model.front(),&self.strategy);
        self.blight.update(&image);
        self.last_front_bucket=bucket;
        self.last_territory_revision=self.strategy.territory_revision;
    }
    pub fn update(&mut self,seconds:f64){
        let dt=seconds.clamp(0.0,0.10);
        self.ui_time_s += dt as f32;
        let shift=is_key_down(KeyCode::LeftShift)||is_key_down(KeyCode::RightShift);
        if is_key_pressed(KeyCode::T){self.strategy_visible=!self.strategy_visible;}
        if is_key_pressed(KeyCode::N){
            if shift {
                self.strategy.weena_autonomy=!self.strategy.weena_autonomy;
                self.encounter_notice=Some(format!("WEENA AUTONOMY: {}",
                    if self.strategy.weena_autonomy{"ENABLED"}else{"PAUSED"}));
            }else{
                self.strategy.blight_autonomy=!self.strategy.blight_autonomy;
                self.encounter_notice=Some(format!("BLIGHT AUTONOMY: {}",
                    if self.strategy.blight_autonomy{"ENABLED"}else{"PAUSED"}));
            }
        }
        // Site-level industrial actions use the selected navigable waypoint.
        // I: capacity, K: kugelblitz, U: Guf node, P: fire at selected site.
        let action=if is_key_pressed(KeyCode::I){Some(Project::Industry)}
            else if is_key_pressed(KeyCode::K){Some(Project::Kugelblitz)}
            else if is_key_pressed(KeyCode::U){Some(Project::GufNode)}else{None};
        if let Some(project)=action {
            if let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0)) {
                self.encounter_notice=Some(match self.strategy.project(site,project){
                    Ok(message)=>message,Err(reason)=>reason.into(),
                });
            }else{self.encounter_notice=Some("SELECT A NAMED INDUSTRIAL SYSTEM".into());}
        }
        if is_key_pressed(KeyCode::M){
            if shift {
                if let Some(site)=self.current_ship_site() {
                    let label=format!("MEMETIC BROADCAST / {}",self.strategy.systems[site].name);
                    self.encounter_notice=Some(match self.strategy.broadcast_memetic_record(site,label){
                        Ok(eta)=>format!("MEMETIC TRIE BROADCAST FROM {} / HORIZON T+{eta:.0}",
                            self.strategy.systems[site].name),
                        Err(reason)=>reason.into(),
                    });
                }else{
                    self.report_notice("ARRIVE AT A STAR SYSTEM FOR MEMETIC BROADCAST");
                }
            }else if let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0)){
                match self.convoy_origin.take(){
                    None=>{
                        if self.strategy.systems[site].owner==Faction::Drummers{
                            self.convoy_origin=Some(site);
                            self.report_notice(&format!(
                                "CONVOY ORIGIN: {} / SELECT DESTINATION + M",
                                self.strategy.systems[site].name));
                        }else{self.report_notice("SELECT DRUMMER CONVOY ORIGIN");}
                    }
                    Some(source) if source==site=>{
                        self.report_notice("CONVOY ROUTE CANCELLED");
                    }
                    Some(source)=>{
                        let message=match self.strategy.send_convoy(source,site){
                            Ok(id)=>format!("CONVOY #{id} DISPATCHED"),
                            Err(err)=>err.into(),
                        };
                        self.report_notice(&message);
                    }
                }
            }else{self.report_notice("SELECT A NAMED SYSTEM FOR CONVOY");}
        }
        if is_key_pressed(KeyCode::P){
            if let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0)){
                let aim=is_key_down(KeyCode::LeftShift)||
                    is_key_down(KeyCode::RightShift);
                self.encounter_notice=Some(if aim{
                    match self.strategy.aim_guf(site){
                        Ok(ready)=>format!("GUF RELAYS SLEWING / READY T+{ready:.0}"),
                        Err(reason)=>reason.into(),
                    }
                }else{
                    match self.strategy.fire_guf(site){
                        Ok(arrival)=>format!("GUF STRIKE ETA T+{arrival:.0}"),
                        Err(reason)=>reason.into(),
                    }
                });
            }
        }
        if is_key_pressed(KeyCode::Y){
            if let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0)) {
                self.encounter_notice=Some(match self.strategy.launch_halo_strike(site){
                    Ok(arrival)=>format!("HALO STRIKE ETA T+{arrival:.0}"),
                    Err(reason)=>reason.into(),
                });
            }
        }
        if is_key_pressed(KeyCode::V){
            if let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0)) {
                self.encounter_notice=Some(match self.strategy.claim_for_weena(site){
                    Ok(arrival)=>format!("WEENA INFLUENCE ETA T+{arrival:.0}"),
                    Err(reason)=>reason.into(),
                });
            }
        }
        if is_key_pressed(KeyCode::J){
            if let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0)) {
                self.encounter_notice=Some(match self.strategy.schedule_blight_seed(
                        self.strategy.systems.iter().enumerate()
                            .filter(|(i,x)|*i!=site&&x.owner==Faction::Blight)
                            .min_by(|a,b|(a.1.pos-self.strategy.systems[site].pos).len()
                                .total_cmp(&(b.1.pos-self.strategy.systems[site].pos).len()))
                            .map(|(i,_)|i).unwrap_or(9),site){
                    Ok(())=>"BLIGHT EXPANSION ORDER IN FLIGHT".into(),
                    Err(reason)=>reason.into(),
                });
            }
        }
        if is_key_pressed(KeyCode::Space){
            self.model.paused=!self.model.paused;
        }
        if is_key_pressed(KeyCode::Q){
            self.model.rate_yr_per_second=
                (self.model.rate_yr_per_second/2.0).max(25.0);
        }
        if is_key_pressed(KeyCode::E){
            self.model.rate_yr_per_second=
                (self.model.rate_yr_per_second*2.0).min(20_000.0);
        }
        if is_key_pressed(KeyCode::Comma){
            self.model.seek(self.model.year-1_000.0);
        }
        if is_key_pressed(KeyCode::Period){
            self.model.seek(self.model.year+1_000.0);
        }
        if is_key_pressed(KeyCode::Home){self.model.seek(0.0);}
        if is_key_pressed(KeyCode::End){
            self.model.seek(100_000.0);
        }
        if is_key_pressed(KeyCode::G){self.grid=!self.grid;}
        if is_key_pressed(KeyCode::L){
            self.local_grid=!self.local_grid;
        }
        if is_key_pressed(KeyCode::B){
            self.show_blight=!self.show_blight;
        }
        if is_key_pressed(KeyCode::H){
            self.show_help=!self.show_help;
        }
        if is_key_pressed(KeyCode::C){
            self.center=V2::default();self.zoom=1.0;self.follow_ship=false;
        }
        if is_key_pressed(KeyCode::O){
            self.center=ORION_OUTBREAK;
            self.zoom=2.5;
            self.follow_ship=false;
        }
        if is_key_pressed(KeyCode::F){
            self.focus_ship(3.1);
            self.local_grid=true;
        }
        if is_key_pressed(KeyCode::Z){
            self.zoom=(self.zoom*0.85).max(0.50);
        }
        if is_key_pressed(KeyCode::X){
            self.zoom=(self.zoom*1.17).min(12.0);
        }
        let (_,wheel)=mouse_wheel();
        if wheel!=0.0 {
            self.zoom=(self.zoom*(1.0+wheel*0.12).max(0.2))
                .clamp(0.5,12.0);
        }
        let pan_speed=11_000.0*dt/
            self.zoom.max(0.5) as f64;
        if is_key_down(KeyCode::A)||is_key_down(KeyCode::Left){
            self.center.x-=pan_speed;
            self.follow_ship=false;
        }
        if is_key_down(KeyCode::D)||is_key_down(KeyCode::Right){
            self.center.x+=pan_speed;
            self.follow_ship=false;
        }
        if is_key_down(KeyCode::W)||is_key_down(KeyCode::Up){
            self.center.y+=pan_speed;
            self.follow_ship=false;
        }
        if is_key_down(KeyCode::S)||is_key_down(KeyCode::Down){
            self.center.y-=pan_speed;
            self.follow_ship=false;
        }
        let mouse=vec2(mouse_position().0,mouse_position().1);
        if is_mouse_button_down(MouseButton::Right) &&
            mouse.x<self.map_width() {
            if let Some(last)=self.dragging {
                let s=self.pixels_per_ly() as f64;
                self.center.x-=(mouse.x-last.x) as f64/s;
                self.center.y+=(mouse.y-last.y) as f64/s;
                self.follow_ship=false;
            }
            self.dragging=Some(mouse);
        }else{self.dragging=None;}
        if is_mouse_button_pressed(MouseButton::Left) &&
            mouse.x<self.map_width() {
            let camp_btn=self.campaign_button_rect();
            let best_btn=self.bestiary_button_rect();
            let merg_btn=self.merger_button_rect();
            let ship_btn=self.focus_ship_button_rect();
            let gal_btn=self.galaxy_view_button_rect();
            let pause_btn=self.pause_clock_button_rect();
            let (fly_btn,rkm_btn,tid_btn,box_btn)=self.briefing_buttons();
            let has_briefing=self.selected.and_then(|p|self.strategy.nearest(p,500.0)).is_some();

            if camp_btn.contains(mouse) {
                self.pending_ui_action=Some(OverworldUiAction::OpenCampaigns);
            }else if best_btn.contains(mouse) {
                self.pending_ui_action=Some(OverworldUiAction::OpenBestiary);
            }else if merg_btn.contains(mouse) {
                self.pending_ui_action=Some(OverworldUiAction::OpenMergerLab);
            }else if ship_btn.contains(mouse) {
                self.focus_ship(3.2);
                self.report_notice("CAMERA LOCKED ON YOUR FLAGSHIP");
            }else if gal_btn.contains(mouse) {
                self.center=V2::default();
                self.zoom=1.0;
                self.follow_ship=false;
                self.report_notice("FULL MILKY WAY VIEW — WATCH BLIGHT EXPANSION");
            }else if pause_btn.contains(mouse) {
                self.model.paused=!self.model.paused;
            }else if has_briefing && fly_btn.contains(mouse) {
                if self.model.depart(0.76) {
                    self.model.paused=false;
                    self.follow_ship=true;
                    self.encounter_notice=Some("RELATIVISTIC BURN ENGAGED (0.76c) — FOLLOWING SHIP".into());
                }
            }else if has_briefing && rkm_btn.contains(mouse) {
                self.pending_ui_action=Some(OverworldUiAction::LaunchIntercept);
            }else if has_briefing && tid_btn.contains(mouse) {
                self.pending_ui_action=Some(OverworldUiAction::LaunchTidal);
            }else if has_briefing && box_btn.contains(mouse) {
                self.pending_ui_action=Some(OverworldUiAction::LaunchBoxing);
            }else if let Some(index)=self.waypoint_at(mouse){
                let is_double=self.last_click_site
                    .is_some_and(|(prev,t)| prev==index && (self.ui_time_s - t) < 0.45);
                self.last_click_site=Some((index,self.ui_time_s));
                self.selected=Some(WAYPOINTS[index].pos);
                self.selected_name=Some(WAYPOINTS[index].name);
                self.model.choose(WAYPOINTS[index].pos);
                if is_double {
                    if self.model.depart(0.76) {
                        self.model.paused=false;
                        self.follow_ship=true;
                        self.encounter_notice=Some(format!("DEPARTING @ 0.76c -> {}", self.site_label(index)));
                    }
                }else{
                    let dist=(WAYPOINTS[index].pos-self.model.position).len();
                    if dist>500.0 {
                        self.encounter_notice=Some(format!("SELECTED {} ({:.0} ly) — DOUBLE-CLICK OR [ENTER] TO FLY", self.site_label(index), dist));
                    }else{
                        self.encounter_notice=Some(format!("DOCKED AT {} — CLICK [1 FLEET] [2 TIDAL] OR [7 BOXING]", self.site_label(index)));
                    }
                }
            }else{
                self.selected=Some(self.screen_to_world(mouse));
                self.selected_name=None;
                if let Some(selected)=self.selected{
                    self.model.choose(selected);
                }
            }
        }
        if is_key_pressed(KeyCode::Enter) {
            if self.model.depart(0.76){
                self.model.paused=false;
                self.follow_ship=true;
                self.encounter_notice=Some("RELATIVISTIC FLIGHT ACTIVE (0.76c)".into());
            }
        }
        if is_key_pressed(KeyCode::Backspace){
            self.model.destination=None;
            self.selected=None;
            self.selected_name=None;
        }
        self.model.tick(dt);
        if self.follow_ship {
            let alpha=(dt * 5.0).clamp(0.05, 0.35);
            self.center += (self.model.position - self.center) * alpha;
        }
        if self.model.year<self.strategy.year {
            // Historical rewind clears orders but preserves the user's AI settings.
            let autonomy=self.strategy.blight_autonomy;
            let weena_auto=self.strategy.weena_autonomy;
            self.strategy=StrategicState::new(self.model.year);
            self.strategy.blight_autonomy=autonomy;
            self.strategy.weena_autonomy=weena_auto;
            self.convoy_origin=None;
        }else{self.strategy.advance_to(self.model.year);}
        let _=self.campaign.evaluate(&self.strategy);
        if let Some(p)=self.model.last_arrival.take(){
            let near=WAYPOINTS.iter().enumerate()
                .find(|(_,site)|(site.pos-p).len()<500.0);
            self.encounter_notice=Some(match near {
                Some((idx,site))=>format!("ARRIVED: {} / encounter available",
                    self.campaign_id.site_display_name(idx, site.name)),
                None=>"ARRIVED: uncharted sector / survey ready".into(),
            });
        }
        self.refresh_occupation();
    }
    fn draw_textures(&self){
        let top=self.world_to_screen(
            V2::new(-MAP_EXTENT_LY,MAP_EXTENT_LY));
        let side=(GALAXY_DIAMETER_LY*self.pixels_per_ly() as f64) as f32;
        let params=DrawTextureParams{
            dest_size:Some(vec2(side,side)),
            ..Default::default()
        };
        draw_texture_ex(&self.base,top.x,top.y,WHITE,params.clone());
        if self.show_blight{
            draw_texture_ex(&self.blight,top.x,top.y,WHITE,params);
        }
    }
    fn draw_galactic_grid(&self){
        if !self.grid{return;}
        let origin=self.world_to_screen(V2::default());
        let scale=self.pixels_per_ly();
        for r in [15_000.0_f64,30_000.0,45_000.0,60_000.0]{
            let radius=r as f32*scale;
            draw_circle_lines(origin.x,origin.y,radius,0.65,
                Color::new(0.62,0.71,0.83,0.23));
            let label=self.world_to_screen(V2::new(-1_700.0,r));
            if label.x>10.0&&label.x<self.map_width()-60.0&&
                label.y>70.0&&label.y<screen_height()-25.0{
                shadow_text(&format!("{:.0} ly",r),
                    label.x+7.0,label.y,14.0,
                    Color::new(0.70,0.77,0.85,0.54));
            }
        }
        for k in 0..12{
            let angle=k as f64*PI/6.0;
            let direction=V2::new(angle.sin(),angle.cos());
            let endpoint=self.world_to_screen(direction*62_000.0);
            draw_line(origin.x,origin.y,endpoint.x,endpoint.y,
                0.65,Color::new(0.72,0.78,0.87,0.22));
            let p=self.world_to_screen(direction*67_000.0);
            if p.x>25.0&&p.x<self.map_width()-25.0&&
               p.y>87.0&&p.y<screen_height()-20.0{
                shadow_text(&format!("{}",k*30),p.x-13.0,p.y,
                    16.0,Color::new(0.75,0.78,0.84,0.65));
            }
        }
        let p=self.world_to_screen(V2::new(0.0,66_000.0));
        if p.x>30.0&&p.x<self.map_width()-45.0&&p.y>75.0{
            shadow_text("GALACTIC LONGITUDE",p.x-76.0,p.y-23.0,
                14.0,Color::new(0.68,0.75,0.90,0.53));
        }
    }
    fn draw_local_grid(&self){
        let origin=self.world_to_screen(ORION_OUTBREAK);
        let scale=self.pixels_per_ly();
        if self.local_grid{
            for r in (2_000..=12_000).step_by(2_000){
                let color=if r==10_000{
                    Color::new(0.94,0.77,0.63,0.60)
                }else{Color::new(0.71,0.54,0.49,0.22)};
                draw_dashed_circle(origin,r as f32*scale,
                    color,160);
            }
            for k in 0..24{
                let a=k as f64*TAU/24.0;
                let end=self.world_to_screen(
                    ORION_OUTBREAK+V2::from_angle(a)*12_000.0);
                draw_line(origin.x,origin.y,end.x,end.y,0.6,
                    Color::new(0.78,0.46,0.38,0.21));
            }
        }
        let reach=self.model.front().reach_ly();
        if reach>100.0{
            draw_dashed_circle(origin,reach as f32*scale,
                Color::new(0.92,0.79,0.68,0.69),144);
            let annotation=self.world_to_screen(
                ORION_OUTBREAK+V2::from_angle(-0.72)*reach);
            if annotation.x>80.0&&
                annotation.x<self.map_width()-210.0 &&
                annotation.y>120.0&&annotation.y<screen_height()-50.0{
                shadow_text(&format!("CAUSAL REACH / {:.0} ly",
                    reach),annotation.x+5.0,annotation.y-9.0,
                    14.0,BONE);
            }
        }
    }
    fn draw_waypoints(&self){
        for (idx,site) in WAYPOINTS.iter().enumerate(){
            let p=self.world_to_screen(site.pos);
            if p.x<5.0||p.x>self.map_width()-20.0||
                p.y<80.0||p.y>screen_height()-50.0{continue;}
            let selected=self.selected_name==Some(site.name);
            let tone=if idx==0{GOLD}else if idx>=4{CYAN}else{BLUE};
            draw_circle_lines(p.x,p.y,selected.then_some(7.2)
                .unwrap_or(4.8),1.15,tone);
            draw_circle(p.x,p.y,1.6,tone);
            if selected||self.zoom>1.3||idx==0||idx==5 {
                let short=if self.campaign_id==CampaignId::BigRippersEschaton {
                    self.site_label(idx)
                }else{
                    match idx{
                        0=>"SOL",1=>"AMICUS",2=>"OLYMPUS",
                        3=>"GREAT LIBRARY",4=>"OUTER ARM",
                        5=>"BEL-AIR",6=>"NEBULAR WASTES",
                        7=>"PERSEUS FRONT",_=>"CANIS EXODUS",
                    }
                };
                shadow_text(short,p.x+9.0,p.y-7.0,14.0,
                    translucent(tone,0.88));
            }
        }
        if self.strategy_visible {
            for site in &self.strategy.systems {
                let p=self.world_to_screen(site.pos);
                if p.x<3.0||p.x>self.map_width()-3.0||p.y<85.0||p.y>screen_height()-45.0{continue;}
                let tone=match site.owner {
                    Faction::Blight=>REDDIM,Faction::Drummers=>CYAN,
                    Faction::Weena=>GOLD,Faction::Independent=>BLUE,
                };
                let radius=7.5+site.industry.min(6.0) as f32*1.1;
                draw_circle_lines(p.x,p.y,radius,1.4,tone);
                if site.array_node {
                    draw_circle_lines(p.x,p.y,radius+6.0,1.0,GOLD);
                }
                if site.kugelblitz>0 {draw_circle(p.x+radius,p.y-radius,3.0,CYAN);}
            }
            for convoy in &self.strategy.convoys {
                let origin=self.world_to_screen(self.strategy.systems[convoy.source].pos);
                let destination=self.world_to_screen(self.strategy.systems[convoy.target].pos);
                draw_line(origin.x,origin.y,destination.x,destination.y,
                    1.0,translucent(CYAN,0.35));
                let ship=self.world_to_screen(convoy.position(
                    self.strategy.year,&self.strategy.systems));
                draw_rectangle(ship.x-3.0,ship.y-3.0,6.0,6.0,CYAN);
                if convoy.escorted {
                    draw_circle_lines(ship.x,ship.y,6.5,1.2,GOLD);
                }
            }
            for (idx,site) in self.strategy.systems.iter().enumerate(){
                if site.owner!=Faction::Weena||!site.array_node{continue;}
                let mount=&self.strategy.guf_mounts[idx];
                if mount.assigned_target.is_none(){continue;}
                let from=self.world_to_screen(site.pos);
                let pointing=guf_geometry::bearing(site.pos,
                    site.pos+V2::from_angle(mount.bearing_at(self.strategy.year))*5000.0);
                let endpoint=site.pos+V2::from_angle(pointing)*3500.0;
                let to=self.world_to_screen(endpoint);
                draw_line(from.x,from.y,to.x,to.y,1.0,
                    translucent(GOLD,0.64));
            }
            for signal in &self.strategy.signals {
                if self.strategy.year<signal.launch_year{continue;}
                let source=self.strategy.systems[signal.source].pos;
                let target=self.strategy.systems[signal.target].pos;
                let physical_target=if signal.kind==crate::strategy::SignalKind::ArrayPulse{
                    source+V2::from_angle(signal.beam_azimuth_rad.unwrap_or(
                        guf_geometry::bearing(source,target)))*(target-source).len()
                }else{target};
                let a=self.world_to_screen(source);
                let b=self.world_to_screen(physical_target);
                let color=match signal.kind{
                    crate::strategy::SignalKind::ArrayPulse=>GOLD,
                    crate::strategy::SignalKind::HaloStrike=>CYAN,
                    crate::strategy::SignalKind::WeenaClaim=>GOLD,
                    crate::strategy::SignalKind::BlightSeed=>REDDIM,
                };
                draw_line(a.x,a.y,b.x,b.y,1.1,translucent(color,0.55));
                let transit=(self.strategy.year-signal.launch_year)/
                    (signal.arrival_year-signal.launch_year).max(1.0);
                let p=a+(b-a)*transit.clamp(0.0,1.0) as f32;
                draw_circle(p.x,p.y,3.0,color);
            }
        }
        // Explicitly label the red Orion Outbreak ground-zero marker so it's never mistaken for the player!
        let p=self.world_to_screen(ORION_OUTBREAK);
        draw_circle(p.x,p.y,3.2,Color::new(0.99,0.24,0.22,0.96));
        draw_circle_lines(p.x,p.y,10.0,1.1,Color::new(0.94,0.22,0.24,0.55));
        if p.x>20.0 && p.x<self.map_width()-110.0 && p.y>90.0 && p.y<screen_height()-60.0 {
            draw_rectangle(p.x+10.0,p.y+2.0,96.0,15.0,Color::new(0.06,0.01,0.02,0.78));
            shadow_text("BLIGHT ZERO",p.x+14.0,p.y+13.0,11.5,REDDIM);
        }
    }
    fn draw_travel(&self, atlas: Option<&SpriteAtlas>){
        let pos=self.world_to_screen(self.model.position);
        let pulse=(self.ui_time_s*4.2).sin()*0.5+0.5;
        if let Some(target)=self.model.destination {
            let end=self.world_to_screen(target);
            let delta=end-pos;
            let len_px=delta.length();
            if len_px>4.0 {
                let steps=(len_px/12.0).ceil().min(350.0) as usize;
                let phase_shift=((self.ui_time_s*6.0) as usize)%3;
                for i in 0..steps {
                    if (i+phase_shift)%3==2{continue;}
                    let a=i as f32/steps.max(1) as f32;
                    let b=(i+1) as f32/steps.max(1) as f32;
                    draw_line(pos.x+delta.x*a,pos.y+delta.y*a,
                        pos.x+delta.x*b,pos.y+delta.y*b,2.0,
                        Color::new(0.36,0.92,1.0,0.82));
                }
                // Route distance + ETA callout at corridor midpoint
                let dist_ly=(target-self.model.position).len();
                if dist_ly>250.0 && len_px>70.0 {
                    let mid=(pos+end)*0.5;
                    let txt=format!("{:.0} ly · {:.0} yr @0.76c", dist_ly, dist_ly/0.76);
                    let tw=measure_text(&txt,None,12,1.0).width+12.0;
                    draw_rectangle(mid.x-tw*0.5,mid.y-18.0,tw,17.0,Color::new(0.02,0.06,0.12,0.88));
                    draw_rectangle_lines(mid.x-tw*0.5,mid.y-18.0,tw,17.0,1.0,CYAN);
                    shadow_text(&txt,mid.x-tw*0.5+6.0,mid.y-5.5,12.0,CYAN);
                }
            }
            draw_circle_lines(end.x,end.y,11.0+pulse*3.0,1.8,CYAN);
            draw_circle(end.x,end.y,2.8,GOLD);
        }

        // Compute ship flight heading (faces destination or north when docked)
        let heading=if let Some(leg)=self.model.travel{
            (leg.destination-leg.position()).normalized()
        }else if let Some(dest)=self.model.destination{
            let d=dest-self.model.position;
            if d.len()>10.0 { d.normalized() } else { V2::new(1.0,0.0) }
        }else{V2::new(1.0,0.0)};
        let screen_ang=(-heading.y).atan2(heading.x) as f32;
        let (hero_id, ship_name, _) = self.hero_sprite_and_name();

        // Luminous gold-cyan beacon aura so YOU are unmistakable from any zoom level!
        draw_circle(pos.x,pos.y,22.0+pulse*4.0,Color::new(0.14,0.72,1.0,0.16));
        draw_circle_lines(pos.x,pos.y,20.0+pulse*3.5,1.8,lerp_color(CYAN,GOLD,pulse));
        if self.model.travel.is_some() {
            // Relativistic warp wake behind cruising flagship
            let back=vec2(-heading.x as f32,heading.y as f32);
            draw_line(pos.x,pos.y,pos.x+back.x*34.0,pos.y+back.y*34.0,4.5,Color::new(0.32,0.92,1.0,0.45));
            draw_line(pos.x,pos.y,pos.x+back.x*22.0,pos.y+back.y*22.0,2.2,WHITE);
        }

        let anim=((self.ui_time_s*8.0) as usize)%ANIM_FRAMES;
        if let Some(at)=atlas {
            let draw_sz=(36.0 + self.zoom.min(4.0)*3.5).clamp(36.0, 52.0);
            let rot=if matches!(hero_id, MonsterId::AlfonsoVishnu) {
                (self.ui_time_s*1.5).sin()*0.08
            }else{
                screen_ang
            };
            at.draw_monster(hero_id, anim, pos, draw_sz, rot, WHITE);
        }else{
            let forward=vec2(heading.x as f32,-heading.y as f32);
            let normal=vec2(-forward.y,forward.x);
            draw_triangle(pos+forward*13.0,pos-forward*7.0+normal*6.0,pos-forward*7.0-normal*6.0,CYAN);
        }

        // Crisp unmistakable "YOU · <SHIP>" badge right above the player flagship!
        let tag=format!("YOU · {ship_name}");
        let tw=measure_text(&tag,None,13,1.0).width+14.0;
        let tx=pos.x-tw*0.5;
        let ty=pos.y-36.0;
        draw_rectangle(tx,ty,tw,18.0,Color::new(0.02,0.06,0.14,0.92));
        draw_rectangle_lines(tx,ty,tw,18.0,1.2,GOLD);
        shadow_text(&tag,tx+7.0,ty+13.0,13.0,GOLD);
    }
    fn draw_logo(&self,audio:&AudioTelemetry){
        let x=22.0;let y=42.0;
        let kick=audio.kick_env;
        let accent_arr=self.campaign_id.spec().accent_rgb;
        let accent=Color::new(accent_arr[0],accent_arr[1],accent_arr[2],1.0);
        // Retro 80s darksynth metallic title glow pulsing gently with the kick drum.
        shadow_text("BLIGHTED GALAXY",x+3.0,y+3.0,38.0,
            lerp_color(Color::new(0.45,0.06,0.14,1.0),MAGENTA_UI,kick*0.55));
        shadow_text("BLIGHTED GALAXY",x,y,38.0,
            Color::new(0.90,0.92,0.96,1.0));
        draw_line(x,y+7.0,x+336.0,y+7.0,2.2,
            lerp_color(Color::new(0.82,0.18,0.28,0.75),accent,kick*0.45));
        let mut rng=Random::new(0xB100D_5EED);
        for _ in 0..42 {
            let px=x+rng.unit() as f32*334.0;
            let py=y+8.0+rng.unit().powi(3) as f32*36.0;
            let power=0.30+0.55*rng.unit() as f32;
            draw_rectangle(px,py,1.5,1.5,Color::new(0.95,0.14,0.22,power));
        }
        shadow_text(self.campaign_id.spec().era_label,
            x,y+26.0,13.5,translucent(accent,0.88));

        // Top-right clickable arcade & camera navigation buttons on the map canvas
        let camp_btn=self.campaign_button_rect();
        let best_btn=self.bestiary_button_rect();
        let merg_btn=self.merger_button_rect();
        let ship_btn=self.focus_ship_button_rect();
        let gal_btn=self.galaxy_view_button_rect();
        let pause_btn=self.pause_clock_button_rect();
        let mouse=vec2(mouse_position().0,mouse_position().1);
        for (rect,label,col) in [
            (camp_btn,"[F1] CAMPAIGNS (5)",GOLD),
            (best_btn,"[F2] MONSTERS (12)",MAGENTA_UI),
            (merg_btn,"[F3] MERGERS (6)",CYAN),
        ]{
            let hov=rect.contains(mouse);
            let border=if hov {WHITE} else {col};
            draw_arcade_panel(rect.x,rect.y,rect.w,rect.h,border,if hov {0.96} else {0.86});
            draw_text(label,rect.x+7.0,rect.y+20.0,13.5,if hov {WHITE} else {col});
        }
        let clock_lbl=if self.model.paused { "[SPACE] PLAY" } else { "[SPACE] PAUSE" };
        for (rect,label,col,active) in [
            (ship_btn,"[F] ZOOM YOU",GOLD,self.follow_ship),
            (gal_btn,"[C] FULL GALAXY",CYAN,!self.follow_ship && self.zoom<=1.25),
            (pause_btn,clock_lbl,if self.model.paused { MAGENTA_UI } else { BONE },self.model.paused),
        ]{
            let hov=rect.contains(mouse);
            let border=if hov || active { WHITE } else { col };
            draw_arcade_panel(rect.x,rect.y,rect.w,rect.h,border,if hov || active { 0.95 } else { 0.80 });
            draw_text(label,rect.x+7.0,rect.y+16.5,12.0,if hov || active { WHITE } else { col });
        }
    }
    fn panel_line(&self,text:&str,x:f32,y:f32,size:f32,tone:Color){
        draw_text(text,x,y,size,tone);
    }
    fn clip_text(text:&str,max_px:f32,font_px:f32)->String {
        if measure_text(text,None,font_px.round() as u16,1.0).width<=max_px {
            return text.to_string();
        }
        let mut out=String::new();
        for ch in text.chars(){
            let mut probe=out.clone();
            probe.push(ch);
            probe.push_str("...");
            if measure_text(&probe,None,font_px.round() as u16,1.0).width>max_px {
                break;
            }
            out.push(ch);
        }
        out.push_str("...");
        out
    }
    fn draw_sidebar(&self,atlas:Option<&SpriteAtlas>,audio:&AudioTelemetry){
        let sh=screen_height();
        let right=self.map_width();
        let w=screen_width()-right;
        let accent_arr=self.campaign_id.spec().accent_rgb;
        let accent=Color::new(accent_arr[0],accent_arr[1],accent_arr[2],1.0);
        draw_rectangle(right,0.0,w,sh,Color::new(0.010,0.015,0.032,0.97));
        draw_line(right,0.0,right,sh,1.4,
            lerp_color(Color::new(0.38,0.56,0.78,0.75),MAGENTA_UI,audio.kick_env*0.45));

        // Reserve bottom space cleanly for the Live Darksynth EQ bar + compact 2-line footer
        let eq_h=66.0;
        let footer_h=38.0;
        let eq_y=sh-footer_h-eq_h-8.0;
        let notice_y=eq_y-8.0;
        let content_limit_y=notice_y-22.0;

        let x=right+14.0;
        let inner_w=(w-26.0).max(200.0);
        // Responsive typography so ZERO overlap ever occurs from 600px to 1440px height!
        let compact=sh<760.0;
        let fs=if compact {14.0} else {16.0};
        let hdr=if compact {15.5} else {18.0};
        let step=if compact {16.8} else {21.0};

        // Personified Hero Command Portrait Card right at top of sidebar!
        let (hero_id, ship_name, pilot_name) = self.hero_sprite_and_name();
        let card_h=if compact { 58.0 } else { 66.0 };
        draw_arcade_panel(x-4.0, 10.0, inner_w+8.0, card_h, GOLD, 0.92);
        if let Some(at)=atlas {
            let anim=((self.ui_time_s*7.0) as usize)%ANIM_FRAMES;
            at.draw_monster(hero_id, anim, vec2(x+26.0, 10.0+card_h*0.5), if compact { 46.0 } else { 54.0 }, 0.0, WHITE);
        }
        let tx=x+56.0;
        let tw=(inner_w-56.0).max(120.0);
        shadow_text(&Self::clip_text(&format!("YOU: {ship_name}"), tw, 15.0), tx, 27.0, 15.0, GOLD);
        self.panel_line(&Self::clip_text(&format!("{pilot_name} // {}", self.campaign_id.spec().title), tw, 12.0), tx, 43.0, 12.0, accent);
        let loc_status=if let Some(leg)=self.model.travel {
            format!("FLYING 0.76c · REM {:.0} yr", leg.remaining_yr())
        }else if let Some(idx)=self.current_ship_site() {
            format!("DOCKED AT {}", self.site_label(idx))
        }else{
            "IN DEEP INTERSTELLAR SPACE".into()
        };
        self.panel_line(&Self::clip_text(&loc_status, tw, 12.5), tx, 59.0, 12.5, CYAN);

        let mut y=10.0+card_h+step*1.05;

        self.panel_line(&format!("CLOCK  T+{:>7.0} yr ({:.0}/s)",self.model.year,self.model.rate_yr_per_second),x,y,fs,GOLD);
        y+=step;
        let radius=self.model.front().reach_ly();
        self.panel_line(&format!("CAUSAL {:>7.0} ly  (0.10 c)",radius),x,y,fs,CYAN);
        y+=step*0.75;
        draw_line(x,y,right+w-14.0,y,0.8,Color::new(0.55,0.68,0.85,0.32));
        y+=step*1.05;

        shadow_text("SELECTED RADIAL SECTOR",x,y,hdr,GOLD);
        y+=step;
        let point=self.selected.unwrap_or(self.model.position);
        let sector=overworld::sector_of(point);
        let status=self.strategy.territory_status(point,self.model.front());
        self.panel_line(&format!("LON {:03}-{:03}d  GC RING {:02}",
            sector.galactic_angle_index*30,(sector.galactic_angle_index+1)*30,sector.galactic_ring_index),x,y,fs,BONE);
        y+=step;
        self.panel_line(&format!("ORION R{:02} AZ {:02}/24  {:.0} ly",
            sector.local_ring_index,sector.local_angle_index,sector.from_outbreak_ly),x,y,fs,CYAN);
        y+=step;
        self.panel_line(&format!("FRONT  {}  (CORE {:.0} ly)",status.name(),sector.from_core_ly),x,y,fs,
            match status {
                SectorStatus::Held=>REDDIM,
                SectorStatus::Contested=>GOLD,
                SectorStatus::Defended=>BLUE,
                SectorStatus::Reclaimed=>CYAN,
                SectorStatus::Unaffected=>BONE,
            });
        y+=step*0.75;
        draw_line(x,y,right+w-14.0,y,0.8,Color::new(0.55,0.68,0.85,0.32));
        y+=step*1.05;

        shadow_text("FLIGHT PLANNER",x,y,hdr,GOLD);
        y+=step;
        if let Some(leg)=self.model.travel {
            self.panel_line(&format!("CRUISE {:.2}c  REM {:.0} yr",leg.cruise_beta,leg.remaining_yr()),x,y,fs,CYAN);
            y+=step;
            self.panel_line(&format!("LEG PROPER {:.0} yr  TOT {:.0}",leg.proper_elapsed_yr,self.model.proper_time_total_yr),x,y,fs,BONE);
            y+=step;
        }else if let Some(dest)=self.model.destination{
            let distance=(dest-self.model.position).len();
            self.panel_line(&format!("DIST {:.0} ly  ETA {:.0} yr @.76c",distance,distance/0.76),x,y,fs,BONE);
            y+=step;
            self.panel_line(&format!("ENTER: DEPART  | PROPER {:.0} yr",self.model.proper_time_total_yr),x,y,fs,CYAN);
            y+=step;
        }else{
            self.panel_line("CLICK STAR + ENTER (0.76 c)",x,y,fs,CYAN);
            y+=step;
            self.panel_line(&format!("TOTAL PROPER {:.0} yr",self.model.proper_time_total_yr),x,y,fs,BLUE);
            y+=step;
        }

        if self.strategy_visible && y+step*4.0<content_limit_y {
            y+=step*0.4;
            draw_line(x,y,right+w-14.0,y,0.8,Color::new(0.55,0.68,0.85,0.32));
            y+=step*1.05;
            shadow_text("STRATEGIC SYSTEM",x,y,hdr,GOLD);
            y+=step;
            if let Some(index)=self.strategy.nearest(point,500.0){
                let s=&self.strategy.systems[index];
                let dname=self.site_label(index);
                self.panel_line(&Self::clip_text(&format!("{} [{}]",dname,s.owner.label()),inner_w,fs),x,y,fs,CYAN);
                y+=step;
                self.panel_line(&format!("IND {:.1}  E {:.0}  M {:.0}  DEF {:.1}",s.industry,s.energy,s.material,s.defense),x,y,fs,BONE);
                y+=step;
                self.panel_line(&format!("HOLES {}  GUF {}  WARD {:.1}",
                    s.kugelblitz,if s.array_node{"ON"}else{"OFF"},s.guf_ward),x,y,fs,GOLD);
                y+=step;
            }
            if y+step*2.5<=content_limit_y {
                self.panel_line(&format!("GUF {:.0}%  WAVES {}  CARGO {}",
                    self.strategy.array_charged,self.strategy.signals.len(),self.strategy.convoys.len()),x,y,fs,BONE);
                y+=step;
                self.panel_line(&format!("AUTO BLIGHT {}  WEENA {}",
                    if self.strategy.blight_autonomy{"ON"}else{"OFF"},
                    if self.strategy.weena_autonomy{"ON"}else{"OFF"}),x,y,fs,REDDIM);
                y+=step;
                self.panel_line(&format!("TRIE ROOTS {}  COEX {:.0}%",
                    self.strategy.patricia_trie.branch_divergence_count(),
                    self.strategy.patricia_trie.average_coexist()*100.0),x,y,fs,CYAN);
            }
        }

        // Transient status notice cleanly above the EQ widget
        if let Some(msg)=&self.encounter_notice{
            let clipped=Self::clip_text(msg,inner_w,13.5);
            draw_text(&clipped,x,notice_y,13.5,CYAN);
        }

        // Live 16-bar Neon Darksynth Soundtrack Equalizer
        draw_synth_hud_bar(x-4.0,eq_y,inner_w+8.0,eq_h,audio);

        // Compact zero-overlap bottom keybind legend (press H for full reference)
        let fy=sh-footer_h+12.0;
        draw_text("1 RKM 2 TIDAL 4 GUF 5 ESC 6 HALO 7 BOX",x,fy,12.5,Color::new(0.72,0.82,0.94,0.92));
        draw_text("I IND K HOLE M CONVOY SH+M TRIE H HELP",x,fy+16.0,12.5,Color::new(0.58,0.68,0.82,0.88));
    }
    fn draw_episode_banner(&self){
        let x=20.0;
        let y=82.0;
        let w=(self.map_width()-40.0).min(680.0).max(360.0);
        let accent_arr=self.campaign_id.spec().accent_rgb;
        let accent=Color::new(accent_arr[0],accent_arr[1],accent_arr[2],1.0);
        draw_arcade_panel(x,y,w,54.0,accent,0.90);
        let done=self.campaign.completed_count();
        if let Some(ch)=self.campaign.current_chapter() {
            let head=Self::clip_text(
                &format!("CHAPTER {} ({done}/6): {}",ch.numeral,ch.title),
                w-22.0,16.5);
            let obj=Self::clip_text(ch.objective,w-22.0,13.5);
            shadow_text(&head,x+11.0,y+21.0,16.5,GOLD);
            shadow_text(&obj,x+11.0,y+42.0,13.5,CYAN);
        }else{
            let head=Self::clip_text(
                &format!("{} COMPLETE (6/6) - PRESS F1 FOR NEW CAMPAIGN",self.campaign_id.spec().title),
                w-22.0,16.5);
            shadow_text(&head,x+11.0,y+21.0,16.5,GOLD);
            shadow_text("Campaign complete - sandbox & galactic Patricia Trie remain active.",
                x+11.0,y+42.0,13.5,CYAN);
        }
    }
    fn draw_mission_briefing(&self){
        let Some(site)=self.selected.and_then(|p|self.strategy.nearest(p,500.0))
            else{return;};
        let s=&self.strategy.systems[site];
        let dname=self.site_label(site);
        let x=20.0;
        let y=screen_height()-162.0;
        let w=(self.map_width()-40.0).max(350.0);
        draw_arcade_panel(x,y,w,74.0,BLUE,0.92);
        let onboard=(self.model.position-s.pos).len()<=500.0;
        let has_convoy=self.strategy.active_convoy_at_site(site).is_some();
        let has_halo=matches!(s.owner,Faction::Blight|Faction::Weena)
            && self.strategy.systems.iter().any(|sys|sys.owner==Faction::Drummers&&sys.kugelblitz>0);
        let state=if !onboard {
            "ROUTE REQUIRED / CLICK + ENTER TO FLY HERE (7 SANDBOX BOXING)".to_string()
        }else if !self.strategy.tactical_ready(site){
            "SYSTEM REARMING / ENCOUNTERS ARE SANDBOX ONLY".to_string()
        }else{
            let mut opts=String::from("MISSION READY / 1 RKM  2 TIDAL");
            if self.strategy.incoming_guf(site).is_some() && s.owner==Faction::Drummers {
                opts.push_str("  4 GUF");
            }
            if has_convoy {opts.push_str("  5 ESCORT");}
            if has_halo {opts.push_str("  6 HALO");}
            opts.push_str("  7 BOXING");
            opts
        };
        let head=Self::clip_text(&format!("TARGET: {dname}"),w-200.0,17.5);
        let line1=Self::clip_text(&state,w-340.0,14.0);
        shadow_text(&head,x+12.0,y+22.0,17.5,GOLD);
        shadow_text(&line1,x+12.0,y+43.0,14.0,
            if onboard&&self.strategy.tactical_ready(site){CYAN}else{BONE});

        // Direct clickable Flight & Tactical Combat buttons inside the briefing card!
        let (fly_r, rkm_r, tid_r, box_r)=self.briefing_buttons();
        let mouse=vec2(mouse_position().0,mouse_position().1);
        let fly_lbl=if onboard { "AT SYSTEM (DOCKED)" } else { "FLY HERE [ENTER]" };
        let fly_col=if onboard { BONE } else { CYAN };
        let fly_hov=fly_r.contains(mouse) && !onboard;
        draw_arcade_panel(fly_r.x,fly_r.y,fly_r.w,fly_r.h,if fly_hov { WHITE } else { fly_col },if fly_hov { 0.96 } else { 0.85 });
        draw_text(fly_lbl,fly_r.x+10.0,fly_r.y+17.5,13.0,if fly_hov { WHITE } else { fly_col });

        for (rect,lbl,col) in [
            (rkm_r,"[1] FLEET",CYAN),
            (tid_r,"[2] TIDAL",GOLD),
            (box_r,"[7] BOXING",MAGENTA_UI),
        ]{
            let hov=rect.contains(mouse);
            draw_arcade_panel(rect.x,rect.y,rect.w,rect.h,if hov { WHITE } else { col },if hov { 0.96 } else { 0.84 });
            draw_text(lbl,rect.x+8.0,rect.y+16.5,12.5,if hov { WHITE } else { col });
        }

        let detail=if let Some((eta,beams,power))=self.strategy.incoming_guf(site){
            (format!("INBOUND GUF {} BEAMS / {:.0} ATTACK / ETA T+{:.0} / WARD {:.1}",
                beams,power,eta,s.guf_ward),REDDIM)
        }else if let Some(origin)=self.convoy_origin{
            (format!("CONVOY SOURCE {} / SELECT DRUMMER DESTINATION + M",
                self.site_label(origin)),CYAN)
        }else if let Some((assigned,aligned,ready))=self.strategy
            .guf_alignment_status(site).filter(|status|status.0>0){
            (format!("GUF AIM {} MOUNTS / {} ALIGNED / READY T+{:.0}",
                assigned,aligned,ready),GOLD)
        }else if let Some(p)=MissionProfile::from_strategy(
            &self.strategy,site,TacticalKind::Intercept){
            (format!("ENEMY SHIELD {:.2e} J / FIRE {:.2}s / AMMO {} / ESCORTS {}",
                p.enemy_shield_j,p.enemy_fire_interval_s,p.ammo_units,p.escort_count),BLUE)
        }else{
            let rearm=self.strategy.tactical_rearm_remaining(site).unwrap_or(0.0);
            (format!("INDUSTRY {:.1} / DEFENSE {:.1} / REARM {:.0} galactic yr",
                s.industry,s.defense,rearm),BLUE)
        };
        shadow_text(&Self::clip_text(&detail.0,w-340.0,13.5),x+12.0,y+63.0,13.5,detail.1);
    }
    fn timeline(&self){
        let x=22.0;
        let y=screen_height()-30.0;
        let length=(self.map_width()-46.0).max(220.0);
        // Single clean header row above timeline bar (zero overlap!)
        let cap=Self::clip_text(
            &format!("{}  |  SPACE PAUSE  Q/E SPEED  ,/. +/-1K YR",self.campaign_id.spec().subtitle),
            length,13.5);
        shadow_text(&cap,x,y-28.0,13.5,Color::new(0.74,0.82,0.92,0.84));
        draw_rectangle(x-4.0,y-19.0,length+8.0,30.0,
            Color::new(0.009,0.013,0.028,0.82));
        draw_line(x,y,x+length,y,1.1,
            Color::new(0.62,0.71,0.83,0.60));
        for i in 0..=5{
            let px=x+i as f32*length/5.0;
            draw_line(px,y-5.0,px,y+5.0,1.0,
                Color::new(0.65,0.69,0.74,0.55));
            shadow_text(&format!("{}k",i*40),px-11.0,y-8.0,
                13.0,BONE);
        }
        let t=(self.model.year/200_000.0).clamp(0.0,1.0) as f32;
        let px=x+t*length;
        draw_circle(px,y,5.0,MAGENTA_UI);
        draw_circle(px,y,2.4,WHITE);
    }
    pub fn draw(&self){
        self.draw_inner(None,&AudioTelemetry::default());
    }
    pub fn draw_with_audio(&self,atlas:&SpriteAtlas,audio:&AudioTelemetry){
        self.draw_inner(Some(atlas),audio);
    }
    fn draw_inner(&self,atlas:Option<&SpriteAtlas>,audio:&AudioTelemetry){
        clear_background(BG);
        self.draw_textures();
        self.draw_galactic_grid();
        self.draw_local_grid();
        self.draw_waypoints();
        self.draw_travel(atlas);
        self.draw_logo(audio);
        self.draw_episode_banner();
        self.draw_sidebar(atlas,audio);
        self.draw_mission_briefing();
        self.timeline();
        if self.show_help {
            let hx=36.0;
            let hy=146.0;
            let hw=(self.map_width()-72.0).max(400.0);
            let hh=318.0;
            draw_arcade_panel(hx,hy,hw,hh,CYAN,0.96);
            let text=[
                ("CONTROLS & GALACTIC STRATEGY REFERENCE",GOLD),
                ("MAP: WASD/Arrows/Right-Drag Pan | Wheel/Z/X Zoom | F Orion | C Core | G/L Grids | B Blight",BONE),
                ("FLIGHT: Left-Click Star + ENTER depart at 0.76c | SPACE Pause | Q/E Speed | ,/. +/-1k yr",CYAN),
                ("INDUSTRY: I Build Ind | K Kugelblitz | U Guf Relay | SH+P Aim / P Fire Guf | Y Halo Strike",GOLD),
                ("DIPLOMACY / AI: M Convoy | SH+M Trie Broadcast | N Blight AI | SH+N Weena AI | V/J Orders",BONE),
                ("TACTICAL BATTLES: 1 RKM | 2 Tidal | 4 Guf Def | 5 Escort | 6 Halo Strike | 7 M3 Boxing",CYAN),
                ("IN COMBAT: SHIFT Magneto-Overdrive Boost | F Hawking EMP Pulse | 4/5/6 Weapons | TAB Return",MAGENTA_UI),
                ("ARCADE MENUS: F1 Campaign Select (5 Campaigns) | F2 Monster Bestiary (12 Pixel Monsters)",GOLD),
                ("DARKSYNTH OST: F7 Cycle Synth Track | F8 Mute | [ / ] Volume | F5/F9 Save/Load | ESC Quit",CYAN),
            ];
            for (i,(line,col)) in text.iter().enumerate(){
                let clipped=Self::clip_text(line,hw-28.0,14.5);
                draw_text(&clipped,hx+14.0,hy+28.0+i as f32*30.0,14.5,*col);
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn world_texture_projection_preserves_orion_geometry(){
        let center=V2::default();
        let (x,y)=tex_xy(center);
        assert_eq!(x,TEX_SIZE as f64/2.0);
        assert_eq!(y,TEX_SIZE as f64/2.0);
        let (a,b)=tex_xy(ORION_OUTBREAK);
        assert!((a-x).abs()<15.0);
        assert!(b>y);
    }
    #[test]
    fn procedural_sector_limits_are_physical(){
        let f=Front::new(100_000.0);
        for i in 0..360{
            let t=i as f64*TAU/360.0;
            assert!(f.sector_reach_ly(t)<=10_000.0);
        }
    }
}
