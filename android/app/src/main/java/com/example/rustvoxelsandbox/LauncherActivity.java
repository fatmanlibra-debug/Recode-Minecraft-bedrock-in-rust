package com.example.rustvoxelsandbox;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.database.Cursor;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.graphics.PixelFormat;
import android.graphics.ColorFilter;
import android.graphics.drawable.Drawable;
import android.view.Gravity;
import android.view.WindowManager;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.content.res.ColorStateList;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.widget.*;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/** Native launcher. Imported packs are data, never executable code. */
public final class LauncherActivity extends Activity {
    private static final int PICK_PACK = 41;
    private static final int EXPORT_WORLD=42, RESTORE_WORLD=43;
    private File exportFile;
    private String exportProfile;
    private int restoreSlot=-1;
    private static final int SLOTS = 6;
    private static final int MAX_PACK = 16 * 1024 * 1024;
    private static final int MAX_EXPANDED = 64 * 1024 * 1024;
    private static final String API = "https://api.github.com/repos/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases?per_page=30";
    private static final String RELEASES = "https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases";
    private SharedPreferences prefs;
    private Spinner worlds, modes, graphics, generation, packFilter;
    private LinearLayout playPage, worldsPage, lockerPage, versionsPage, settingsPage, downloadsList, packList, launchDock, worldList;
    private ScrollView scroll;
    private Button playTab,worldsTab,lockerTab,versionsTab,settingsTab;
    private final Handler downloadHandler=new Handler(Looper.getMainLooper());
    private boolean wide, downloadsPending;
    private final Runnable downloadPulse=new Runnable(){public void run(){if(activeTab==3&&downloadsList!=null&&downloadsPending)refreshDownloads();downloadHandler.postDelayed(this,1500);}};
    private boolean busy=false;
    private int activeTab=0;
    private static final String LEGACY_PACKAGE="com.voxelwild.legacy06";
    private static final String LEGACY="https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-legacy-0.6";
    private static final int INK=0xff121820, PANEL=0xff1c2530, EDGE=0xff354353, TEXT=0xfff2f4f6, MUTED=0xffaebcca, ACCENT=0xff8de5bb;
    private static final int SHELL=0xff171f29;
    private static final String[] GENERATIONS={"Classic","Frontier","Tides","Depths","Archipelago","Expanse"};
    private static final String TIDES_RELEASE=RELEASES+"/tag/voxelwild-tides-isolated-0.8";
    private static final String FRONTIER_RELEASE=RELEASES+"/tag/voxelwild-build-61";
    private EditText name, seed, packSearch;
    private TextView worldTitle;
    private TextView details, status, worldSummary, packSummary, dockInfo;
    private boolean rebuildingWorlds=false;
    private Button play, expedition;
    private int current = 0;
    private JSONArray packs = new JSONArray();

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setStatusBarColor(INK);
        getWindow().setNavigationBarColor(INK);
        getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        prefs = getSharedPreferences("launcher_v1", MODE_PRIVATE);
        try { packs = new JSONArray(prefs.getString("packs", "[]")); } catch (Exception ignored) {}
        current = Math.max(0, Math.min(SLOTS - 1, prefs.getInt("slot", 0)));
        if(state!=null){
            activeTab=Math.max(0,Math.min(4,state.getInt("tab",0)));
            restoreSlot=state.getInt("restoreSlot",-1);
            exportProfile=state.getString("exportProfile");
            int exportSlot=state.getInt("exportSlot",-1);
            if(exportSlot>=0&&exportSlot<SLOTS)exportFile=worldFile(exportSlot);
        }
        ensureBuiltins();
        buildUi();
        readWorld();showTab(activeTab);
    }
    @Override protected void onSaveInstanceState(Bundle out){
        super.onSaveInstanceState(out);out.putInt("tab",activeTab);out.putInt("restoreSlot",restoreSlot);out.putString("exportProfile",exportProfile);
        int slot=-1;for(int i=0;i<SLOTS;i++)if(worldFile(i).equals(exportFile)){slot=i;break;}
        out.putInt("exportSlot",slot);
    }
    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }
    private GradientDrawable background(int color,int stroke,int radius){
        GradientDrawable d=new GradientDrawable();d.setColor(color);d.setCornerRadius(dp(radius));
        if(stroke!=0)d.setStroke(dp(1),stroke);return d;
    }
    private TextView label(String text,int sp){
        TextView v=new TextView(this);v.setText(text);v.setTextSize(sp);v.setTextColor(TEXT);v.setLineSpacing(dp(2),1.0f);return v;
    }
    private void addLabel(LinearLayout root,String text){
        TextView v=label(text,14);v.setTextColor(MUTED);v.setPadding(0,dp(13),0,dp(5));root.addView(v);
    }
    private TextView heading(LinearLayout root,String text,int sp){
        TextView v=label(text,sp);v.setTypeface(Typeface.DEFAULT,Typeface.BOLD);v.setPadding(0,dp(8),0,dp(8));root.addView(v);return v;
    }
    private LinearLayout vertical(){LinearLayout v=new LinearLayout(this);v.setOrientation(LinearLayout.VERTICAL);return v;}
    private LinearLayout card(LinearLayout parent){
        LinearLayout v=vertical();v.setBackground(background(PANEL,EDGE,10));v.setPadding(dp(16),dp(13),dp(16),dp(15));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.setMargins(0,dp(10),0,dp(3));parent.addView(v,lp);return v;
    }
    private Spinner spinner(LinearLayout root,String[] items){
        Spinner s=new Spinner(this);
        ArrayAdapter<String> a=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,items);
        a.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);s.setAdapter(a);s.setMinimumHeight(dp(48));s.setBackgroundTintList(ColorStateList.valueOf(ACCENT));root.addView(s);return s;
    }
    private EditText field(LinearLayout root,String hint){
        EditText v=new EditText(this);v.setSingleLine();v.setHint(hint);v.setTextColor(TEXT);v.setHintTextColor(MUTED);v.setMinimumHeight(dp(48));v.setBackgroundTintList(ColorStateList.valueOf(EDGE));root.addView(v);return v;
    }
    private Button button(LinearLayout root,String text,View.OnClickListener listener){
        Button b=new Button(this);b.setText(text);b.setAllCaps(false);b.setMinHeight(dp(48));b.setTextColor(TEXT);b.setTextSize(15);b.setBackground(background(0xff293644,EDGE,10));b.setPadding(dp(12),dp(8),dp(12),dp(8));b.setOnClickListener(listener);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.setMargins(0,dp(8),0,0);root.addView(b,lp);return b;
    }
    private void primary(Button b){b.setBackground(background(ACCENT,0,10));b.setTextColor(INK);b.setTypeface(Typeface.DEFAULT,Typeface.BOLD);}
    private String key(String suffix){return "world_"+current+"_"+suffix;}
    private boolean locked(){return worldSave().exists()||prefs.getBoolean(key("launched"),false);}
    private void showTab(int tab){
        activeTab=tab;
        playPage.setVisibility(tab==0?View.VISIBLE:View.GONE);
        worldsPage.setVisibility(tab==1?View.VISIBLE:View.GONE);
        lockerPage.setVisibility(tab==2?View.VISIBLE:View.GONE);
        versionsPage.setVisibility(tab==3?View.VISIBLE:View.GONE);
        settingsPage.setVisibility(tab==4?View.VISIBLE:View.GONE);
        launchDock.setVisibility(tab==0?View.VISIBLE:View.GONE);
        Button[] tabs={playTab,worldsTab,lockerTab,versionsTab,settingsTab};
        for(int i=0;i<tabs.length;i++){
            tabs[i].setTextColor(i==tab?ACCENT:MUTED);
            tabs[i].setBackground(background(i==tab?0xff2b453f:SHELL,0,10));
            for(Drawable d:tabs[i].getCompoundDrawables())if(d!=null)d.setTint(i==tab?ACCENT:MUTED);
        }
        if(tab==1)refreshWorldList();
        if(tab==2)refreshLocker();
        if(tab==3)refreshDownloads();
        getWindow().getDecorView().clearFocus();
        scroll.post(()->scroll.scrollTo(0,0));
    }
    private String installedVersion() {
        try{return getPackageManager().getPackageInfo(getPackageName(),0).versionName;}
        catch(Exception ignored){return "0.16.0";}
    }
    private TextView muted(LinearLayout root,String copy,int size){
        TextView v=label(copy,size);v.setTextColor(MUTED);root.addView(v);return v;
    }
    private void imageBanner(LinearLayout root){
        FrameLayout frame=new FrameLayout(this);
        frame.setBackground(background(PANEL,EDGE,10));frame.setClipToOutline(true);
        ImageView image=new ImageView(this);image.setImageResource(R.drawable.atelier_cover);
        image.setScaleType(ImageView.ScaleType.CENTER_CROP);
        image.setContentDescription("Voxelwild coastline artwork");
        frame.addView(image,new FrameLayout.LayoutParams(-1,-1));
        View shade=new View(this);
        GradientDrawable fade=new GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM,new int[]{0x00000000,0x22000000,0xf0101820});
        shade.setBackground(fade);frame.addView(shade,new FrameLayout.LayoutParams(-1,-1));
        LinearLayout copy=vertical();copy.setPadding(dp(16),dp(14),dp(16),dp(15));
        TextView kicker=label("ATELIER  /  0.16",12);kicker.setLetterSpacing(0.10f);kicker.setTextColor(ACCENT);copy.addView(kicker);
        TextView headline=heading(copy,"Make it yours",31);headline.setPadding(0,dp(1),0,dp(2));
        TextView sub=label("A new launcher and original material collection.",14);sub.setTextColor(TEXT);copy.addView(sub);
        FrameLayout.LayoutParams pos=new FrameLayout.LayoutParams(-1,-2,Gravity.BOTTOM);
        frame.addView(copy,pos);
        root.addView(frame,new LinearLayout.LayoutParams(-1,dp(190)));
    }
    private void compact(Button b){
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(52),1);lp.setMargins(dp(2),dp(8),dp(2),0);
        b.setLayoutParams(lp);b.setTextSize(12);b.setPadding(dp(3),0,dp(3),0);
    }
    private void quickWorld(){
        if(busy||!saveWorld())return;
        int slot=-1;
        for(int i=0;i<SLOTS;i++)if(!worldFile(i).exists()&&!prefs.contains("world_"+i+"_name")&&!prefs.getBoolean("world_"+i+"_launched",false)){slot=i;break;}
        if(slot<0){status.setText("All six slots are occupied. Export your worlds before managing them.");return;}
        final int target=slot;
        LinearLayout form=vertical();form.setPadding(dp(20),dp(8),dp(20),dp(8));
        addLabel(form,"Name");EditText newName=field(form,"World name");newName.setText("Island "+(target+1));
        addLabel(form,"Seed");EditText newSeed=field(form,"Unsigned seed");newSeed.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
        newSeed.setText(Long.toString(new Random().nextInt()&0xffffffffL));
        button(form,"Randomize seed",v->newSeed.setText(Long.toString(new Random().nextInt()&0xffffffffL)));
        addLabel(form,"Mode");Spinner mode=spinner(form,new String[]{"Creative","Survival"});mode.setSelection(1);
        addLabel(form,"Terrain");Spinner terrain=spinner(form,GENERATIONS);terrain.setSelection(5);
        ScrollView frame=new ScrollView(this);frame.addView(form);
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle("Create a world").setView(frame)
            .setPositiveButton("Create",null).setNegativeButton("Cancel",null).create();
        dialog.setOnShowListener(v->dialog.getButton(AlertDialog.BUTTON_POSITIVE).setOnClickListener(b->{
            String n=newName.getText().toString().trim(),q=newSeed.getText().toString().trim();
            if(n.isEmpty()||n.length()>60){newName.setError("Use 1–60 characters");return;}
            try{long value=Long.parseLong(q);if(value<0||value>4294967295L)throw new NumberFormatException();}
            catch(NumberFormatException ex){newSeed.setError("Use a seed from 0 to 4294967295");return;}
            if(worldFile(target).exists()||prefs.contains("world_"+target+"_name")||prefs.getBoolean("world_"+target+"_launched",false)){status.setText("Slot is no longer empty.");dialog.dismiss();return;}
            String k="world_"+target+"_";
            if(!prefs.edit().putInt("slot",target).putString(k+"name",n).putString(k+"seed",q)
                  .putInt(k+"mode",mode.getSelectedItemPosition()).putInt(k+"generator",terrain.getSelectedItemPosition()).putInt(k+"graphics",0).commit()){
                status.setText("Could not save new profile.");return;
            }
            current=target;readWorld();refreshWorldPicker();dialog.dismiss();showTab(0);status.setText("World ready to play.");
        }));
        dialog.show(); // setOnShow runs after the buttons exist
    }
    private void refreshWorldList(){
        if(worldList==null)return;
        worldList.removeAllViews();
        for(int i=0;i<SLOTS;i++){
            final int slot=i;
            String k="world_"+i+"_";
            String n=prefs.getString(k+"name","World "+(i+1));
            boolean saved=worldFile(i).isFile();
            int gen=Math.max(0,Math.min(5,prefs.getInt(k+"generator",saved?0:5)));
            LinearLayout c=card(worldList);
            if(i==current)c.setBackground(background(PANEL,ACCENT,14));
            LinearLayout line=new LinearLayout(this);line.setGravity(Gravity.CENTER_VERTICAL);c.addView(line);
            TextView icon=label(i==current?"◆":"◇",24);icon.setTextColor(ACCENT);
            icon.setGravity(Gravity.CENTER);icon.setBackground(background(0xff2a3e3c,0,12));
            line.addView(icon,new LinearLayout.LayoutParams(dp(40),dp(40)));
            LinearLayout title=vertical();title.setPadding(dp(8),0,0,0);line.addView(title,new LinearLayout.LayoutParams(0,-2,1));
            heading(title,n,16).setPadding(0,0,0,dp(2));
            muted(title,GENERATIONS[gen]+" · "+(saved?"Saved world":"No save yet")+" · "+prefs.getStringSet(k+"packs",Collections.emptySet()).size()+" packs",12);
            Button choose=new Button(this);choose.setAllCaps(false);choose.setText(i==current?"Selected":"Select");choose.setContentDescription("Select "+n);choose.setTextSize(12);choose.setTextColor(i==current?ACCENT:TEXT);choose.setMinWidth(0);choose.setMinimumWidth(0);choose.setMinHeight(dp(46));choose.setPadding(dp(8),0,dp(8),0);choose.setBackground(background(i==current?0xff2a453e:0xff293644,0,9));
            LinearLayout.LayoutParams action=new LinearLayout.LayoutParams(-2,dp(46));action.setMargins(dp(8),0,0,0);line.addView(choose,action);
            choose.setOnClickListener(v->{
                if(busy||!saveWorld())return;
                current=slot;readWorld();refreshWorldPicker();refreshWorldList();scroll.post(()->scroll.scrollTo(0,0));status.setText("Selected "+name.getText());
            });
            if(i==current){choose.setEnabled(false);choose.setTextColor(ACCENT);}
        }
    }
    private String[] worldLabels(){
        String[] labels=new String[SLOTS];
        for(int i=0;i<SLOTS;i++){
            String k="world_"+i+"_";String n=prefs.getString(k+"name","World "+(i+1));
            labels[i]=(i+1)+"  "+n+(worldFile(i).isFile()?"  · saved":prefs.getBoolean(k+"launched",false)?"  · started":"  · new");
        }
        return labels;
    }
    private void refreshWorldPicker(){
        if(worlds==null)return;
        rebuildingWorlds=true;
        try{
            int slot=current;
            ArrayAdapter<String> a=new ArrayAdapter<>(this,android.R.layout.simple_spinner_item,worldLabels());
            a.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
            worlds.setAdapter(a);worlds.setSelection(slot,false);
        }finally{rebuildingWorlds=false;}
    }
    private void buildUi(){
        LinearLayout outer=vertical();outer.setBackgroundColor(INK);outer.setFocusableInTouchMode(true);
        wide=getResources().getConfiguration().screenWidthDp>=600;
        if(android.os.Build.VERSION.SDK_INT>=35){
            outer.setOnApplyWindowInsetsListener((view,insets)->{
                android.graphics.Insets bars=insets.getInsets(android.view.WindowInsets.Type.systemBars()|android.view.WindowInsets.Type.displayCutout());
                view.setPadding(bars.left,bars.top,bars.right,bars.bottom);return insets;
            });
        }
        LinearLayout brand=new LinearLayout(this);brand.setGravity(Gravity.CENTER_VERTICAL);brand.setPadding(dp(18),dp(6),dp(18),dp(6));brand.setBackgroundColor(SHELL);
        TextView mark=label("V",24);mark.setGravity(Gravity.CENTER);mark.setTypeface(Typeface.DEFAULT,Typeface.BOLD);mark.setBackground(background(ACCENT,0,12));mark.setTextColor(INK);
        brand.addView(mark,new LinearLayout.LayoutParams(dp(40),dp(40)));
        LinearLayout wordmark=vertical();wordmark.setPadding(dp(12),0,0,0);brand.addView(wordmark,new LinearLayout.LayoutParams(0,-2,1));
        TextView title=heading(wordmark,"Voxelwild",21);title.setPadding(0,0,0,0);
        muted(wordmark,"Atelier · "+installedVersion(),12);
        TextView offline=label("LOCAL",11);offline.setTextColor(ACCENT);offline.setPadding(dp(9),dp(5),dp(9),dp(5));offline.setBackground(background(0xff29443d,0,9));brand.addView(offline);
        outer.addView(brand,new LinearLayout.LayoutParams(-1,dp(64)));
        LinearLayout body=new LinearLayout(this);body.setOrientation(wide?LinearLayout.HORIZONTAL:LinearLayout.VERTICAL);outer.addView(body,new LinearLayout.LayoutParams(-1,0,1));
        LinearLayout nav=new LinearLayout(this);nav.setOrientation(wide?LinearLayout.VERTICAL:LinearLayout.HORIZONTAL);nav.setPadding(dp(6),dp(5),dp(6),dp(5));nav.setBackgroundColor(SHELL);
        playTab=navButton(nav,"Home",0);
        worldsTab=navButton(nav,"Library",1);
        lockerTab=navButton(nav,"Discover",2);
        versionsTab=navButton(nav,"Versions",3);
        settingsTab=navButton(nav,"Settings",4);
        if(wide)body.addView(nav,new LinearLayout.LayoutParams(dp(148),-1));
        LinearLayout main=vertical();body.addView(main,wide?new LinearLayout.LayoutParams(0,-1,1):new LinearLayout.LayoutParams(-1,0,1));
        scroll=new ScrollView(this);scroll.setFillViewport(true);scroll.setClipToPadding(false);main.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        LinearLayout content=vertical();content.setPadding(dp(16),dp(12),dp(16),dp(16));scroll.addView(content);
        playPage=vertical();worldsPage=vertical();lockerPage=vertical();versionsPage=vertical();settingsPage=vertical();
        content.addView(playPage);content.addView(worldsPage);content.addView(lockerPage);content.addView(versionsPage);content.addView(settingsPage);
        if(!wide)body.addView(nav,new LinearLayout.LayoutParams(-1,dp(66)));

        heading(playPage,"Home",28);
        imageBanner(playPage);
        LinearLayout profile=card(playPage);
        muted(profile,"CURRENT INSTANCE",11);worldTitle=heading(profile,"Selected world",22);
        worlds=spinner(profile,worldLabels());worlds.setSelection(current);
        details=muted(profile,"",13);worldSummary=muted(profile,"",12);
        LinearLayout shortcuts=new LinearLayout(this);shortcuts.setOrientation(LinearLayout.HORIZONTAL);profile.addView(shortcuts);
        compact(button(shortcuts,"Manage",v->showTab(1)));
        compact(button(shortcuts,"New world",v->quickWorld()));
        compact(button(shortcuts,"Content",v->showTab(2)));
        expedition=button(playPage,"START REEF EXPEDITION",v->{
            if(locked()){status.setText("Choose an unused slot for a reef expedition.");return;}
            generation.setSelection(5);modes.setSelection(1);launch(true);
        });
        LinearLayout notes=card(playPage);heading(notes,"Atelier 0.16",18);
        muted(notes,"New instance library, content browser, tracked APK downloads and redesigned original block materials.",14);
        LinearLayout links=new LinearLayout(this);links.setOrientation(LinearLayout.HORIZONTAL);notes.addView(links);
        compact(button(links,"Release history",v->showTab(3)));
        compact(button(links,"Website",v->browse("https://voxelwild.evenhoneydew4.chatgpt.site")));
        button(playPage,"Controls & field guide",v->new AlertDialog.Builder(this).setTitle("Field guide")
            .setMessage("BAG opens the item grid. Select a toolbar slot, then tap an item to assign it. Survival shows supplies you own. CRAFTS opens recipes; MAKE crafts the chosen recipe near the required station. A water jar can pour a source with placement; USE still captures fish. In Creative, select Water source from the last inventory page, tap to place and hold to remove. Flow and gravity are active in Expanse terrain. Export worlds before switching editions.")
            .setPositiveButton("Close",null).show());

        heading(worldsPage,"Instance library",28);muted(worldsPage,"Your worlds, editions and installed content.",14);
        LinearLayout libraryActions=new LinearLayout(this);worldsPage.addView(libraryActions);compact(button(libraryActions,"Create instance",v->quickWorld()));compact(button(libraryActions,"Play selected",v->launch(false)));
        worldList=vertical();worldsPage.addView(worldList);
        LinearLayout settings=card(worldsPage);heading(settings,"World settings",18);
        addLabel(settings,"World name");name=field(settings,"World name");
        addLabel(settings,"Seed");seed=field(settings,"0–4294967295");seed.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
        addLabel(settings,"Game mode");modes=spinner(settings,new String[]{"Creative — unlimited blocks","Survival — collect, craft and eat"});
        addLabel(settings,"Terrain edition");generation=spinner(settings,new String[]{"Classic (0.6 terrain)","Frontier (0.7 oceans and biomes)","Tides (0.8 reefs and marine life)","Depths (0.8.1 salvage and currents)","Archipelago (islands and lagoons)","Expanse (192-block worlds and rivers)"});
        addLabel(settings,"Graphics");graphics=spinner(settings,new String[]{"Stable — fixed distance, calm visuals","Low — 2-chunk view","Adaptive — performance scaling"});
        primary(button(settings,"Save world settings",v->{
            if(!busy&&saveWorld()){refreshWorldPicker();refreshWorldList();refreshDetails();status.setText("World settings saved.");}
        }));
        button(settings,"World packs",v->showTab(2));
        button(settings,"Play selected world",v->launch(false));
        LinearLayout backup=card(worldsPage);heading(backup,"Transfer & backup",18);
        muted(backup,"Restore exported worlds into an unused slot without overwriting the source.",14);
        button(backup,"Export world backup",v->exportWorld());button(backup,"Restore into empty world",v->restoreWorld());

        heading(lockerPage,"Discover content",28);packSummary=muted(lockerPage,"",13);
        primary(button(lockerPage,"Import pack",v->openPack()));
        muted(lockerPage,"Original content for your selected instance.",13);
        button(lockerPage,"Browse project pack downloads",v->browse("https://voxelwild.evenhoneydew4.chatgpt.site/#packs"));
        packSearch=field(lockerPage,"Search packs");packSearch.setContentDescription("Search packs");
        packSearch.addTextChangedListener(new android.text.TextWatcher(){
            public void beforeTextChanged(CharSequence s,int start,int count,int after){}
            public void onTextChanged(CharSequence s,int start,int before,int count){refreshLocker();}
            public void afterTextChanged(android.text.Editable e){}
        });
        packFilter=spinner(lockerPage,new String[]{"All packs","Behavior packs","Resource packs","Active in this world","Built-in catalog","Imported"});
        packFilter.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
            public void onItemSelected(AdapterView<?> a,View v,int position,long id){if(activeTab==2)refreshLocker();}
            public void onNothingSelected(AdapterView<?> a){}
        });
        packList=vertical();lockerPage.addView(packList);

        heading(versionsPage,"Versions & downloads",27);
        downloadsList=vertical();versionsPage.addView(downloadsList);
        primary(button(versionsPage,"Check for releases",v->versionManager()));
        LinearLayout currentCard=card(versionsPage);heading(currentCard,"Atelier "+installedVersion(),19);
        muted(currentCard,"Current edition • Six terrain editions built in. Your older APKs can remain alongside this one.",14);
        primary(button(currentCard,"Play current edition",v->showTab(0)));
        editionCard(versionsPage,"Estuary 0.15.0","com.voxelwild.estuary015",RELEASES+"/tag/voxelwild-estuary-0.15.0-3","Previous water and inventory edition.");
        editionCard(versionsPage,"Expanse 0.14.0","com.voxelwild.expanse014",RELEASES+"/tag/voxelwild-expanse-0.14.0-1","Previous engine; 192-block worlds and recipe book.");
        editionCard(versionsPage,"Homestead 0.13.0","com.voxelwild.homestead013",RELEASES+"/tag/voxelwild-homestead-0.13.0-2","Farming, crates and camping. Original terrain remains available.");
        editionCard(versionsPage,"Archipelago 0.12.0","com.voxelwild.archipelago012",RELEASES+"/tag/voxelwild-archipelago-0.12.0-1","Previous island edition; back up worlds before returning.");
        editionCard(versionsPage,"Meadow 0.11.0","com.voxelwild.meadow011",RELEASES+"/tag/voxelwild-meadow-0.11.0-2","Previous visual edition; transfer worlds using backup and restore.");
        editionCard(versionsPage,"Horizon 0.10.0","com.voxelwild.horizon010",RELEASES+"/tag/voxelwild-horizon-0.10.0-2","Earlier visual edition; export worlds before restoring here.");
        editionCard(versionsPage,"Clearwater 0.9.0","com.voxelwild.clearwater09",RELEASES+"/tag/voxelwild-clearwater-0.9.0-1","Previous visual release; export your worlds before restoring here.");
        editionCard(versionsPage,"Migration Preview 0.8.2","com.voxelwild.mobile.qa",RELEASES+"/tag/voxelwild-migration-0.8.2-3","Previous compatibility release.");
        editionCard(versionsPage,"Tides 0.8","com.voxelwild.tides08",TIDES_RELEASE,"Reefs, sea caves and aquatic life.");
        editionCard(versionsPage,"Frontier / original","com.voxelwild.game",FRONTIER_RELEASE,"Original standard package; may contain an earlier or later installed build.");
        editionCard(versionsPage,"Classic 0.6",LEGACY_PACKAGE,LEGACY,"Separate legacy engine and worlds.");
        editionCard(versionsPage,"Depths Preview 0.8.1","com.voxelwild.depthspreview",RELEASES,"Independent preview; export a backup before migrating.");
        LinearLayout safety=card(versionsPage);heading(safety,"Version archive",18);
        muted(safety,"Older preview editions stay installed separately. Choose a release after backing up worlds.",14);
        button(safety,"Browse published versions",v->versionManager());

        heading(settingsPage,"Settings",28);
        LinearLayout preferences=card(settingsPage);heading(preferences,"Instance preferences",18);
        muted(preferences,"Graphics and world configuration are saved independently per instance.",14);
        button(preferences,"Manage selected instance",v->showTab(1));
        button(preferences,"Manage active content",v->{packFilter.setSelection(3);showTab(2);});
        LinearLayout data=card(settingsPage);heading(data,"Storage & backups",18);
        button(data,"Export selected world",v->exportWorld());button(data,"Restore world backup",v->restoreWorld());
        LinearLayout about=card(settingsPage);heading(about,"About Voxelwild",18);
        muted(about,"Atelier "+installedVersion()+" · Independent Rust voxel sandbox.",14);
        button(about,"Project website",v->browse("https://voxelwild.evenhoneydew4.chatgpt.site"));
        button(about,"Release notes",v->browse(RELEASES));
        status=label("",12);status.setTextColor(ACCENT);status.setMaxLines(3);status.setPadding(dp(16),dp(3),dp(16),dp(3));main.addView(status);
        launchDock=vertical();launchDock.setPadding(dp(4),dp(5),dp(4),dp(3));launchDock.setBackground(background(SHELL,EDGE,14));
        dockInfo=muted(launchDock,"",12);dockInfo.setPadding(dp(8),0,dp(8),0);
        play=button(launchDock,"PLAY WORLD",v->launch(false));primary(play);play.setTextSize(19);
        play.setMinimumHeight(dp(58));
        LinearLayout.LayoutParams dockParams=new LinearLayout.LayoutParams(-1,-2);dockParams.setMargins(dp(12),0,dp(12),dp(7));main.addView(launchDock,dockParams);
        setContentView(outer);outer.requestApplyInsets();outer.requestFocus();
        worlds.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener(){
            public void onItemSelected(AdapterView<?> a,View v,int position,long id){
                if(!rebuildingWorlds&&a.getSelectedItemPosition()==position&&position!=current){
                    if(busy||!saveWorld()){worlds.setSelection(current);return;}
                    current=position;readWorld();if(activeTab==2)refreshLocker();
                }
            }
            public void onNothingSelected(AdapterView<?> a){}
        });
        AdapterView.OnItemSelectedListener updateSummary=new AdapterView.OnItemSelectedListener(){
            public void onItemSelected(AdapterView<?> a,View v,int position,long id){refreshDetails();}
            public void onNothingSelected(AdapterView<?> a){}
        };
        modes.setOnItemSelectedListener(updateSummary);generation.setOnItemSelectedListener(updateSummary);
    }
    private Drawable navIcon(final int kind){
        return new Drawable(){
            private final Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);
            @Override public void draw(Canvas c){
                c.save();c.translate(getBounds().left,getBounds().top);c.scale(getBounds().width()/24f,getBounds().height()/24f);
                paint.setColor(Color.WHITE);paint.setStyle(Paint.Style.STROKE);paint.setStrokeWidth(1.8f);paint.setStrokeCap(Paint.Cap.ROUND);paint.setStrokeJoin(Paint.Join.ROUND);
                Path p=new Path();
                switch(kind){
                    case 0:p.moveTo(3,11);p.lineTo(12,3);p.lineTo(21,11);p.moveTo(5,10);p.lineTo(5,21);p.lineTo(10,21);p.lineTo(10,15);p.lineTo(14,15);p.lineTo(14,21);p.lineTo(19,21);p.lineTo(19,10);c.drawPath(p,paint);break;
                    case 1:c.drawRoundRect(new RectF(3,4,9,20),1.5f,1.5f,paint);c.drawRoundRect(new RectF(12,4,18,20),1.5f,1.5f,paint);c.drawLine(21,6,21,18,paint);break;
                    case 2:c.drawCircle(12,12,9,paint);p.moveTo(15.8f,8.2f);p.lineTo(13.6f,13.6f);p.lineTo(8.2f,15.8f);p.lineTo(10.4f,10.4f);p.close();c.drawPath(p,paint);break;
                    case 3:c.drawLine(12,3,12,15,paint);p.moveTo(7,10);p.lineTo(12,15);p.lineTo(17,10);c.drawPath(p,paint);p.reset();p.moveTo(4,16);p.lineTo(4,21);p.lineTo(20,21);p.lineTo(20,16);c.drawPath(p,paint);break;
                    default:c.drawCircle(12,12,4,paint);c.drawCircle(12,12,9,paint);for(int i=0;i<8;i++){double a=i*Math.PI/4;c.drawLine(12+(float)Math.cos(a)*9,12+(float)Math.sin(a)*9,12+(float)Math.cos(a)*11,12+(float)Math.sin(a)*11,paint);}break;
                }c.restore();
            }
            @Override public void setAlpha(int a){paint.setAlpha(a);}
            @Override public void setColorFilter(ColorFilter cf){paint.setColorFilter(cf);invalidateSelf();}
            @Override public int getOpacity(){return PixelFormat.TRANSLUCENT;}
            @Override public int getIntrinsicHeight(){return dp(20);}
            @Override public int getIntrinsicWidth(){return dp(20);}
        };
    }
    private Button navButton(LinearLayout nav,String text,int tab){
        Button b=new Button(this);b.setText(text);b.setAllCaps(false);b.setTextColor(MUTED);b.setTextSize(wide?14:11);
        b.setGravity(Gravity.CENTER);b.setPadding(dp(2),0,dp(2),0);b.setMinWidth(0);b.setMinimumWidth(0);b.setMinHeight(dp(48));
        // An actual text label remains visible and accessible on all widths.
        b.setContentDescription(text);b.setOnClickListener(v->showTab(tab));
        Drawable icon=navIcon(tab);icon.setBounds(0,0,dp(20),dp(20));icon.setTint(MUTED);
        b.setCompoundDrawables(wide?icon:null,wide?null:icon,null,null);b.setCompoundDrawablePadding(dp(4));
        LinearLayout.LayoutParams lp=wide?new LinearLayout.LayoutParams(-1,dp(52)):new LinearLayout.LayoutParams(0,-1,1);
        lp.setMargins(dp(2),dp(2),dp(2),dp(2));nav.addView(b,lp);return b;
    }
    private void editionCard(LinearLayout root,String name,String pkg,String page,String description){
        LinearLayout c=card(root);heading(c,name,18);muted(c,description,13);
        String installed=null;
        try{installed=getPackageManager().getPackageInfo(pkg,0).versionName;}catch(PackageManager.NameNotFoundException ignored){}
        if(installed!=null){
            muted(c,"Installed · "+installed,13);
            primary(button(c,"Open installed edition",v->{Intent i=getPackageManager().getLaunchIntentForPackage(pkg);if(i!=null)startActivity(i);else status.setText("Installed edition has no launcher.");}));
        }else{
            muted(c,"Not installed · separate app",13);
            String asset=null;
            if(pkg.equals("com.voxelwild.estuary015"))asset="voxelwild-estuary-0.15.0.apk";
            else if(pkg.equals("com.voxelwild.expanse014"))asset="voxelwild-expanse-0.14.0.apk";
            else if(pkg.equals("com.voxelwild.homestead013"))asset="voxelwild-homestead-0.13.0.apk";
            else if(pkg.equals("com.voxelwild.archipelago012"))asset="voxelwild-archipelago-0.12.0.apk";
            else if(pkg.equals("com.voxelwild.meadow011"))asset="voxelwild-meadow-0.11.0.apk";
            else if(pkg.equals("com.voxelwild.horizon010"))asset="voxelwild-horizon-0.10.0.apk";
            if(asset!=null){final String url=page.replace("/tag/","/download/")+"/"+asset;primary(button(c,"Download APK",v->new AlertDialog.Builder(this).setTitle("Install separate edition").setMessage("Android will require confirmation. Keep existing apps and back up your worlds.").setPositiveButton("Download",(d,w)->queueDownload(url)).setNegativeButton("Cancel",null).show()));}
            button(c,"Open release notes",v->browse(page));
        }
    }
    private JSONArray recipesOf(JSONObject p){JSONArray a=p.optJSONArray("recipes");return a==null?new JSONArray():a;}
    private JSONObject texturesOf(JSONObject p){JSONObject a=p.optJSONObject("textures");return a==null?new JSONObject():a;}
    private boolean supported(JSONObject p){return recipesOf(p).length()>0||texturesOf(p).length()>0||p.optInt("palette",0)>0;}
    private void ensureBuiltins(){
        try{
            // Persisted IDs remain stable across app upgrades. All content is original project data.
            String[][] items={{"builtin:trailcraft","Trailcraft","behavior","4,2,27,2;8,1,37,1,13,1;15,2,3,1"},{"builtin:autumn","Amber woodland","resource","1"},{"builtin:coastal","Coastal stone","resource","2"},{"builtin:divers","Diver workshop","behavior","40,2,62,1;45,1,48,2,46,2;51,3,8,8"},
                {"builtin:shore","Shore builder","behavior","61,2,88,4;52,2,89,4;18,2,93,4"},
                {"builtin:metal","Island smith","behavior","82,2,86,1;81,2,78,1,76,2"},
                {"builtin:reefcolors","Reef tones","resource","3"},
                {"builtin:mist","Mistwood","resource","4"},
                {"builtin:camp","Camp kitchen","behavior","39,4,91,2;55,1,56,2,65,1"}};
            for(String[] it:items){boolean found=false;for(int i=0;i<packs.length();i++)if(it[0].equals(packs.getJSONObject(i).optString("uuid")))found=true;if(found)continue;
                JSONObject p=new JSONObject();p.put("uuid",it[0]);p.put("name",it[1]);p.put("kind",it[2]);p.put("builtin",true);JSONArray recipes=new JSONArray();
                if("behavior".equals(it[2]))for(String recipe:it[3].split(";"))recipes.put(recipe);else p.put("palette",Integer.parseInt(it[3]));
                p.put("recipes",recipes);packs.put(p);
            }
            // Ship the project's three verified .mcpack files for offline one-tap activation.
            // All three use exactly the same bounded parser as imported content.
            for(String file:new String[]{"riverstone","workshop","tidecraft"}){
                try(InputStream in=getAssets().open("packs/"+file+".mcpack")){
                    JSONObject pack=inspectPackBytes(limitedRead(in,MAX_PACK));String id=pack.getString("uuid");boolean found=false;
                    for(int i=0;i<packs.length();i++)if(id.equals(packs.getJSONObject(i).optString("uuid")))found=true;
                    if(!found){pack.put("builtin",true);pack.put("catalog",true);packs.put(pack);}
                }catch(Exception e){android.util.Log.w("Voxelwild","Bundled pack rejected: "+file,e);}
            }
            prefs.edit().putString("packs",packs.toString()).commit();
        }catch(Exception e){android.util.Log.w("Voxelwild","Could not initialize built-in locker",e);}
    }
    private void refreshLocker(){
        if(packList==null)return;packList.removeAllViews();
        Set<String> active=enabledPacks();
        int filter=packFilter==null?0:packFilter.getSelectedItemPosition();
        if(packSummary!=null)packSummary.setText(packs.length()+" available · "+active.size()+" active · "+name.getText().toString());
        int visible=0;
        for(int i=0;i<packs.length();i++){
            JSONObject p=packs.optJSONObject(i);if(p==null)continue;String id=p.optString("uuid");boolean on=active.contains(id);
            String type=p.optString("kind",texturesOf(p).length()>0?"resource":"behavior");
            String filterText=packSearch==null?"":packSearch.getText().toString().trim().toLowerCase(Locale.ROOT);
            if(!p.optString("name").toLowerCase(Locale.ROOT).contains(filterText))continue;
            if(filter==4&&!p.optBoolean("builtin"))continue;
            if(filter==5&&p.optBoolean("builtin"))continue;
            if(filter==1&&!"behavior".equals(type)&&!"combined".equals(type))continue;
            if(filter==2&&!"resource".equals(type)&&!"combined".equals(type))continue;
            if(filter==3&&!on)continue;
            visible++;
            LinearLayout c=card(packList);
            LinearLayout row=new LinearLayout(this);row.setGravity(Gravity.CENTER_VERTICAL);c.addView(row);
            TextView glyph=label("resource".equals(type)?"▧":"✦",22);glyph.setTextColor(ACCENT);glyph.setGravity(Gravity.CENTER);glyph.setBackground(background("resource".equals(type)?0xff3a425f:0xff2b4b41,0,12));
            row.addView(glyph,new LinearLayout.LayoutParams(dp(48),dp(48)));
            LinearLayout names=vertical();names.setPadding(dp(12),0,0,0);row.addView(names,new LinearLayout.LayoutParams(0,-2,1));
            heading(names,p.optString("name"),17).setPadding(0,0,0,dp(3));
            TextView tag=label((p.optBoolean("catalog")?"Project pack · ":p.optBoolean("builtin")?"Built-in · ":"Imported · ")+type+(on?" · Active":""),12);tag.setTextColor(on?ACCENT:MUTED);names.addView(tag);
            String info=p.optInt("palette",0)>0?"Original texture palette. Only one palette can be active; custom block textures can override it.":recipesOf(p).length()+" recipes · "+texturesOf(p).length()+" texture tiles";
            c.addView(label(info,15));
            Button toggle=button(c,on?"Deactivate":p.optBoolean("catalog")?"Install "+p.optString("name"):p.optBoolean("builtin")?"Install & activate":"Activate",v->togglePack(id));if(!on&&supported(p))primary(toggle);toggle.setEnabled(supported(p)&&!busy);
            if(!p.optBoolean("builtin"))button(c,"Remove from locker",v->removePack(id));
        }
        if(visible==0)muted(packList,"No packs match this filter.",14);
    }
    private void togglePack(String id){
        if(busy)return;Set<String> active=enabledPacks();boolean on=active.contains(id);
        if(on)active.remove(id);else {
            JSONObject chosen=null;for(int i=0;i<packs.length();i++){JSONObject p=packs.optJSONObject(i);if(p!=null&&id.equals(p.optString("uuid")))chosen=p;}
            if(chosen==null||!supported(chosen))return;
            if(chosen.optInt("palette",0)>0)for(int i=0;i<packs.length();i++){
                JSONObject p=packs.optJSONObject(i);if(p!=null&&p.optInt("palette",0)>0)active.remove(p.optString("uuid"));
            }
            active.add(id);
        }
        if(prefs.edit().putStringSet(key("packs"),active).commit()){refreshDetails();refreshLocker();status.setText(on?"Pack deactivated":"Pack installed and active for this world");}
    }
    private void removePack(String id){
        if(busy)return;
        new AlertDialog.Builder(this).setTitle("Remove pack?").setMessage("The imported content will be removed from all worlds. Existing placed blocks remain.")
          .setPositiveButton("Remove",(d,w)->{try{JSONArray next=new JSONArray();for(int i=0;i<packs.length();i++){JSONObject p=packs.getJSONObject(i);if(!id.equals(p.optString("uuid")))next.put(p);}
              SharedPreferences.Editor e=prefs.edit().putString("packs",next.toString());for(int slot=0;slot<SLOTS;slot++){String k="world_"+slot+"_packs";Set<String> a=new HashSet<>(prefs.getStringSet(k,Collections.emptySet()));a.remove(id);e.putStringSet(k,a);}if(e.commit()){packs=next;refreshDetails();refreshLocker();}
          }catch(Exception ex){status.setText("Removal failed: "+ex.getMessage());}}).setNegativeButton("Cancel",null).show();
    }
    private File worldFile(int slot){return new File(getFilesDir(),slot==0?"world.ron":"world_"+slot+".ron");}
    private File worldSave(){return worldFile(current);}
    private void readWorld() {
        name.setText(prefs.getString(key("name"),"World " + (current+1)));
        seed.setText(prefs.getString(key("seed"),String.valueOf(20260L + current * 7919L)));
        seed.setEnabled(!worldSave().exists()&&!prefs.getBoolean(key("launched"),false));
        modes.setSelection(prefs.getInt(key("mode"),locked()?0:1)==1?1:0);
        generation.setSelection(Math.max(0,Math.min(5,prefs.getInt(key("generator"),locked()?0:5))));
        generation.setEnabled(!locked());
        // Changing an existing world between creative and survival would invalidate inventory semantics.
        modes.setEnabled(!worldSave().exists()&&!prefs.getBoolean(key("launched"),false));
        graphics.setSelection(Math.min(2,Math.max(0,prefs.getInt(key("graphics"),0))));
        refreshDetails(); status.setText("");
    }
    private boolean saveWorld() {
        String n=name.getText().toString().trim();
        if(n.isEmpty()||n.length()>60) { status.setText("Enter a world name of 1–60 characters."); return false; }
        String s=seed.getText().toString().trim();
        try { long v=Long.parseLong(s); if(v<0||v>4294967295L) throw new NumberFormatException(); }
        catch(NumberFormatException e){status.setText("Seed must be a whole number from 0 to 4294967295.");return false;}
        return prefs.edit().putInt("slot",current).putString(key("name"),n)
            .putString(key("seed"),s).putInt(key("mode"),modes.getSelectedItemPosition())
            .putInt(key("graphics"),graphics.getSelectedItemPosition()).putInt(key("generator"),generation.getSelectedItemPosition()).commit();
    }
    private Set<String> enabledPacks() { return new HashSet<>(prefs.getStringSet(key("packs"),Collections.emptySet())); }
    private void refreshDetails() {
        if(expedition!=null)expedition.setVisibility(locked()?View.GONE:View.VISIBLE);
        int saved=0;for(int i=0;i<SLOTS;i++)if(worldFile(i).isFile())saved++;
        if(worldSummary!=null)worldSummary.setText(saved+" saved · "+(SLOTS-saved)+" without saves");
        int gen=Math.max(0,Math.min(5,generation.getSelectedItemPosition()));
        if(worldTitle!=null)worldTitle.setText(name.getText().toString());
        if(dockInfo!=null)dockInfo.setText(name.getText().toString()+"  •  "+GENERATIONS[gen]+"  •  "+(modes.getSelectedItemPosition()==1?"Survival":"Creative"));
        String recovery=worldSave().getName().replace(".ron",".recovery");
        if(new File(getFilesDir(),recovery).exists()){
            details.setText("World needs recovery. Original file is protected; export before attempting repair.");
        }else details.setText((locked()?"Saved/started · ":"New world · ")+GENERATIONS[gen]+" · "+(modes.getSelectedItemPosition()==1?"Survival":"Creative")+" · "+enabledPacks().size()+" active packs");
    }
    private void versionManager() {
        status.setText("Loading version history…");
        new Thread(() -> {
            java.net.HttpURLConnection connection=null;
            try {
                connection=(java.net.HttpURLConnection)new java.net.URL(API).openConnection();
                connection.setConnectTimeout(8000);connection.setReadTimeout(8000);
                connection.setRequestProperty("Accept","application/vnd.github+json");
                connection.setRequestProperty("User-Agent","Voxelwild-Launcher/0.16");
                if(connection.getResponseCode()!=200)throw new IOException("GitHub returned "+connection.getResponseCode());
                JSONArray releases;
                try(InputStream input=connection.getInputStream()){releases=new JSONArray(new String(limitedRead(input,1024*1024),StandardCharsets.UTF_8));}
                ArrayList<String> titles=new ArrayList<>(),links=new ArrayList<>();
                String prefix=RELEASES+"/download/";
                for(int i=0;i<releases.length();i++){
                    JSONObject release=releases.getJSONObject(i);
                    if(release.optBoolean("draft"))continue;
                    JSONArray assets=release.optJSONArray("assets");if(assets==null)continue;
                    for(int k=0;k<assets.length();k++){
                        JSONObject asset=assets.getJSONObject(k);String link=asset.optString("browser_download_url");
                        String filename=asset.optString("name");
                        if(!filename.endsWith(".apk")||!filename.startsWith("voxelwild-")||!link.startsWith(prefix)
                           ||!link.endsWith("/"+filename))continue;
                        titles.add((release.optBoolean("prerelease")?"Preview · ":"")+release.optString("name",release.optString("tag_name"))+" · "+filename+" · "+(asset.optLong("size")/1000000L)+" MB");
                        links.add(link);
                    }
                }
                runOnUiThread(()->{
                    if(isFinishing())return;
                    status.setText("Archive downloads are not necessarily compatible updates. Read release notes first.");
                    if(titles.isEmpty()){browse(RELEASES);return;}
                    new AlertDialog.Builder(this).setTitle("Released Voxelwild versions")
                        .setItems(titles.toArray(new String[0]),(dialog,which)->{
                            new AlertDialog.Builder(this).setTitle("Download "+titles.get(which))
                                .setMessage("This is a release archive, not a verified update. Prefer the independent migration edition or a matching signed update. Never uninstall a world you still need.")
                                .setPositiveButton("Download",(d,w)->queueDownload(links.get(which)))
                                .setNegativeButton("Cancel",null).show();
                        }).setNeutralButton("All release notes",(dialog,which)->browse(RELEASES))
                        .setNegativeButton("Close",null).show();
                });
            }catch(Exception ex){runOnUiThread(()->{if(!isFinishing()){status.setText("Version history unavailable. Opening the official release list.");browse(RELEASES);}});}
            finally{if(connection!=null)connection.disconnect();}
        }).start();
    }
    private boolean archiveUrl(String url){
        return url!=null&&url.startsWith(RELEASES+"/download/")&&url.matches("https://github\\.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/download/[A-Za-z0-9._-]+/voxelwild-[A-Za-z0-9._-]+\\.apk");
    }
    private void queueDownload(String url){
        if(!archiveUrl(url)){status.setText("Unrecognized release asset.");return;}
        String filename=Uri.parse(url).getLastPathSegment();
        try{
            DownloadManager dm=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);
            JSONArray records=new JSONArray(prefs.getString("downloads","[]"));
            if(records.length()>=40){status.setText("Download history is full. Remove a finished or canceled entry first.");return;}
            for(int i=0;i<records.length();i++){
                JSONObject record=records.getJSONObject(i);if(!url.equals(record.optString("url")))continue;
                try(Cursor q=dm.query(new DownloadManager.Query().setFilterById(record.getLong("id")))){
                    if(q!=null&&q.moveToFirst()&&q.getInt(q.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS))!=DownloadManager.STATUS_FAILED){showTab(3);status.setText("This archive is already in Downloads.");return;}
                }
            }
            DownloadManager.Request request=new DownloadManager.Request(Uri.parse(url));
            request.setTitle(filename);request.setDescription("Voxelwild release archive");
            request.setMimeType("application/vnd.android.package-archive");
            request.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
            request.setDestinationInExternalFilesDir(this,Environment.DIRECTORY_DOWNLOADS,System.currentTimeMillis()+"-"+filename);
            long id=dm.enqueue(request);
            JSONObject entry=new JSONObject();entry.put("id",id);entry.put("name",filename);entry.put("url",url);records.put(entry);
            if(!prefs.edit().putString("downloads",records.toString()).commit()){dm.remove(id);throw new IOException("Could not persist download.");}
            showTab(3);status.setText("Download queued. Android will ask before installing.");
        }catch(Exception e){status.setText("Download unavailable: "+e.getMessage());}
    }
    private void refreshDownloads(){
        if(downloadsList==null)return;
        downloadsList.removeAllViews();downloadsPending=false;
        DownloadManager dm=(DownloadManager)getSystemService(DOWNLOAD_SERVICE);
        try{
            JSONArray records=new JSONArray(prefs.getString("downloads","[]"));
            if(records.length()==0){muted(downloadsList,"No active downloads",13);return;}
            for(int i=records.length()-1;i>=0;i--){
                JSONObject record=records.getJSONObject(i);long id=record.getLong("id");
                int state=-1;long bytes=0,total=-1;
                try(Cursor q=dm.query(new DownloadManager.Query().setFilterById(id))){
                    if(q!=null&&q.moveToFirst()){state=q.getInt(q.getColumnIndexOrThrow(DownloadManager.COLUMN_STATUS));bytes=q.getLong(q.getColumnIndexOrThrow(DownloadManager.COLUMN_BYTES_DOWNLOADED_SO_FAR));total=q.getLong(q.getColumnIndexOrThrow(DownloadManager.COLUMN_TOTAL_SIZE_BYTES));}
                }
                LinearLayout c=card(downloadsList);heading(c,record.optString("name"),15);
                if(state==DownloadManager.STATUS_SUCCESSFUL){
                    muted(c,"Downloaded · confirm installation in Android",13);
                    button(c,"Remove from history",v->forgetDownload(id));
                    button(c,"Open APK",v->{try{Uri uri=dm.getUriForDownloadedFile(id);if(uri==null)throw new IOException("Download unavailable");Intent intent=new Intent(Intent.ACTION_VIEW).setDataAndType(uri,"application/vnd.android.package-archive");intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);startActivity(intent);}catch(Exception e){status.setText("Open from Android Downloads or use the release page.");}});
                }else if(state==DownloadManager.STATUS_FAILED||state==-1){
                    muted(c,"Download unavailable or removed",13);button(c,"Retry",v->{forgetDownload(id);queueDownload(record.optString("url"));});button(c,"Remove from history",v->forgetDownload(id));
                }else{
                    downloadsPending=true;int pct=total>0?(int)Math.min(100,bytes*100/total):0;muted(c,total>0?pct+"% · "+bytes/1000000+" / "+total/1000000+" MB":"Waiting for download",13);
                    ProgressBar progress=new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);progress.setIndeterminate(total<=0);progress.setMax(100);progress.setProgress(pct);c.addView(progress,new LinearLayout.LayoutParams(-1,dp(8)));
                    button(c,"Cancel download",v->{dm.remove(id);refreshDownloads();});
                }
            }
        }catch(Exception e){muted(downloadsList,"Download history unavailable.",13);}
    }
    private void forgetDownload(long id){
        try{JSONArray prior=new JSONArray(prefs.getString("downloads","[]")),next=new JSONArray();
            for(int i=0;i<prior.length();i++){JSONObject row=prior.getJSONObject(i);if(row.getLong("id")!=id)next.put(row);}
            if(prefs.edit().putString("downloads",next.toString()).commit())refreshDownloads();
        }catch(Exception e){status.setText("Could not update download history.");}
    }
    @Override protected void onStart(){super.onStart();downloadHandler.removeCallbacks(downloadPulse);downloadHandler.postDelayed(downloadPulse,1500);}
    @Override protected void onStop(){downloadHandler.removeCallbacks(downloadPulse);super.onStop();}
    private void browse(String url) {
        try { startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse(url))); }
        catch(Exception e){status.setText("No web browser is available. Releases: "+url);}
    }
    private void exportWorld() {
        if(busy||!saveWorld())return;
        if(!worldSave().isFile()){status.setText("Play this world and let it save before exporting.");return;}
        try{
            JSONObject meta=new JSONObject();
            meta.put("format",1);meta.put("name",name.getText().toString().trim());
            meta.put("seed",seed.getText().toString().trim());meta.put("mode",modes.getSelectedItemPosition());meta.put("generator",generation.getSelectedItemPosition());
            exportProfile=meta.toString();exportFile=worldSave();
            Intent intent=new Intent(Intent.ACTION_CREATE_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);intent.setType("application/zip");
            intent.putExtra(Intent.EXTRA_TITLE,"voxelwild-world-"+(current+1)+".zip");
            startActivityForResult(intent,EXPORT_WORLD);
        }catch(Exception e){status.setText("Export failed: "+e.getMessage());}
    }
    private void writeBackup(Uri uri) {
        final File src=exportFile;final String profile=exportProfile;
        if(src==null||profile==null){status.setText("Export session expired. Try again.");return;}
        new Thread(()->{
            try{
                byte[] world;try(InputStream in=new FileInputStream(src)){world=limitedRead(in,16*1024*1024);}
                try(OutputStream out=getContentResolver().openOutputStream(uri,"w")){
                    if(out==null)throw new IOException("Cannot open destination.");
                    try(java.util.zip.ZipOutputStream zip=new java.util.zip.ZipOutputStream(out)){
                        JSONObject checkedProfile=new JSONObject(profile);checkedProfile.put("sha256",digest(world));
                        zip.putNextEntry(new ZipEntry("profile.json"));zip.write(checkedProfile.toString().getBytes(StandardCharsets.UTF_8));zip.closeEntry();
                        zip.putNextEntry(new ZipEntry("world.ron"));zip.write(world);zip.closeEntry();
                    }
                }
                runOnUiThread(()->status.setText("World backup exported. Packs must be imported separately."));
            }catch(Exception e){runOnUiThread(()->status.setText("Export failed: "+e.getMessage()));}
        }).start();
    }
    private void restoreWorld() {
        if(busy)return;
        if(worldSave().exists()||prefs.getBoolean(key("launched"),false)){
            status.setText("Select an unused world slot to restore without overwriting data.");return;
        }
        restoreSlot=current;
        Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT);intent.addCategory(Intent.CATEGORY_OPENABLE);intent.setType("application/zip");
        startActivityForResult(intent,RESTORE_WORLD);
    }
    private void readBackup(Uri uri) {
        final int slot=restoreSlot;
        if(slot<0||slot>=SLOTS)return;
        busy=true;play.setEnabled(false);worlds.setEnabled(false);expedition.setEnabled(false);status.setText("Reading world backup…");
        new Thread(()->{
            try{
                byte[] compressed;
                try(InputStream in=getContentResolver().openInputStream(uri)){if(in==null)throw new IOException("Cannot open backup.");compressed=limitedRead(in,16*1024*1024);}
                byte[] world=null;JSONObject meta=null;
                try(ZipInputStream zip=new ZipInputStream(new ByteArrayInputStream(compressed))){
                    ZipEntry entry;int entries=0;
                    while((entry=zip.getNextEntry())!=null){
                        if(++entries>2)throw new IOException("Unexpected backup entries.");
                        if("profile.json".equals(entry.getName())&&meta==null)meta=new JSONObject(new String(limitedRead(zip,8192),StandardCharsets.UTF_8));
                        else if("world.ron".equals(entry.getName())&&world==null)world=limitedRead(zip,16*1024*1024);
                        else throw new IOException("Unexpected backup file.");
                    }
                }
                if(meta==null||meta.optInt("format")!=1||world==null||world.length==0)throw new IOException("Invalid backup format.");
                if(meta.has("sha256")&&!digest(world).equalsIgnoreCase(meta.getString("sha256")))throw new IOException("Backup checksum does not match.");
                int gen=meta.optInt("generator",0);
                if(gen<0||gen>5)throw new IOException("This world requires a newer engine.");
                String ron=new String(world,StandardCharsets.UTF_8).trim();
                if(!ron.startsWith("(")||!ron.endsWith(")")||!ron.contains("seed:")||!ron.contains("edits:"))throw new IOException("Backup does not contain a recognizable Voxelwild world.");
                String n=meta.getString("name"),seedText=meta.getString("seed");long seedValue=Long.parseLong(seedText);int mode=meta.getInt("mode");
                if(n.trim().isEmpty()||n.length()>60||seedValue<0||seedValue>4294967295L||mode<0||mode>1)throw new IOException("Invalid world profile.");
                // No paths from the archive are used for filesystem operations.
                File dest=new File(getFilesDir(),slot==0?"world.ron":"world_"+slot+".ron");
                if(dest.exists()||prefs.getBoolean("world_"+slot+"_launched",false))throw new IOException("Destination slot is no longer empty.");
                android.util.AtomicFile atomic=new android.util.AtomicFile(dest);FileOutputStream output=null;
                try{output=atomic.startWrite();output.write(world);atomic.finishWrite(output);}
                catch(IOException ex){if(output!=null)atomic.failWrite(output);throw ex;}
                String k="world_"+slot+"_";
                if(!prefs.edit().putString(k+"name",n).putString(k+"seed",seedText).putInt(k+"mode",mode).putInt(k+"generator",gen).putBoolean(k+"launched",true).commit())throw new IOException("Backup saved but profile settings could not be persisted.");
                runOnUiThread(()->{busy=false;play.setEnabled(true);worlds.setEnabled(true);expedition.setEnabled(true);readWorld();refreshWorldPicker();refreshWorldList();status.setText("Backup restored into an unused slot.");});
            }catch(Exception e){runOnUiThread(()->{busy=false;play.setEnabled(true);worlds.setEnabled(true);expedition.setEnabled(true);status.setText("Restore failed: "+e.getMessage());});}
        }).start();
    }
    private void openPack() {
        if(busy)return;
        Intent intent=new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE); intent.setType("*/*");
        startActivityForResult(intent,PICK_PACK);
    }
    @Override protected void onActivityResult(int request,int result,Intent data) {
        super.onActivityResult(request,result,data);
        if(result!=RESULT_OK||data==null||data.getData()==null)return;
        if(request==EXPORT_WORLD){writeBackup(data.getData());return;}
        if(request==RESTORE_WORLD){readBackup(data.getData());return;}
        if(request!=PICK_PACK)return;
        Uri uri=data.getData();
        busy=true;play.setEnabled(false); worlds.setEnabled(false); status.setText("Reading pack…");
        new Thread(() -> {
            try {
                JSONObject pack=inspectPack(uri);
                runOnUiThread(() -> {
                    try {
                        JSONArray next=new JSONArray(); String id=pack.getString("uuid");
                        for(int i=0;i<packs.length();i++) if(!packs.getJSONObject(i).getString("uuid").equals(id)) next.put(packs.getJSONObject(i));
                        if(next.length()>=32)throw new IOException("Pack library is limited to 32 imports.");
                        next.put(pack); if(!prefs.edit().putString("packs",next.toString()).commit())throw new IOException("Could not save pack library.");
                        packs=next; Set<String> enabled=enabledPacks();
                        if(supported(pack))enabled.add(id);else enabled.remove(id);
                        prefs.edit().putStringSet(key("packs"),enabled).apply(); refreshDetails();
                        status.setText("Imported "+pack.getString("name")+": "+recipesOf(pack).length()+" recipes, "+texturesOf(pack).length()+" textures. Supported content is active.");refreshLocker();
                    } catch(Exception e){status.setText("Import failed: "+e.getMessage());}
                    busy=false;play.setEnabled(true); worlds.setEnabled(true);refreshLocker();
                });
            } catch(Exception e){runOnUiThread(() -> {status.setText("Import rejected: "+e.getMessage());busy=false;play.setEnabled(true); worlds.setEnabled(true);refreshLocker();});}
        }).start();
    }
    private static String digest(byte[] bytes)throws Exception{
        byte[] hash=java.security.MessageDigest.getInstance("SHA-256").digest(bytes);
        StringBuilder out=new StringBuilder(64);for(byte b:hash)out.append(String.format(Locale.ROOT,"%02x",b&255));return out.toString();
    }
    private static byte[] limitedRead(InputStream input,int max) throws IOException {
        ByteArrayOutputStream out=new ByteArrayOutputStream(); byte[] buf=new byte[8192]; int n;
        while((n=input.read(buf))!=-1) { if(out.size()+n>max)throw new IOException("File exceeds size limit.");out.write(buf,0,n); }
        return out.toByteArray();
    }
    private JSONObject inspectPack(Uri uri)throws Exception {
        byte[] bytes;
        try(InputStream input=getContentResolver().openInputStream(uri)){
            if(input==null)throw new IOException("Cannot open selected file.");
            bytes=limitedRead(input,MAX_PACK);
        }
        return inspectPackBytes(bytes);
    }
    private JSONObject inspectPackBytes(byte[] bytes)throws Exception {
        JSONObject manifest=null;
        JSONArray recipes=new JSONArray(); JSONObject textures=new JSONObject();
        int total=0,entries=0;
        try(ZipInputStream zip=new ZipInputStream(new ByteArrayInputStream(bytes))){
            ZipEntry entry;
            while((entry=zip.getNextEntry())!=null){
                if(++entries>2048)throw new IOException("Too many archive entries.");
                if(entry.isDirectory())continue;
                String path=entry.getName();
                if(path.startsWith("/")||path.contains("..")||path.contains("\\")||path.indexOf(0)>=0)throw new IOException("Unsafe archive path.");
                // No extraction. Bound decompression even for files that are not recognized.
                int limit=Math.min(MAX_EXPANDED-total,2*1024*1024);
                if(limit<=0)throw new IOException("Expanded pack exceeds limit.");
                byte[] content=limitedRead(zip,limit); total+=content.length;
                if(path.equals("manifest.json")){
                    if(manifest!=null)throw new IOException("Duplicate manifest.");
                    manifest=new JSONObject(new String(content,StandardCharsets.UTF_8));
                }else if(path.startsWith("textures/blocks/")&&path.endsWith(".png")){
                    int tile=textureTile(path.substring("textures/blocks/".length(),path.length()-4));
                    if(tile>=0){String rgb=decodeTexture(content);if(rgb!=null)textures.put(String.valueOf(tile),rgb);}
                }else if(path.startsWith("recipes/")&&path.endsWith(".json")&&recipes.length()<128){
                    try { String recipe=parseRecipe(new JSONObject(new String(content,StandardCharsets.UTF_8)));if(recipe!=null)recipes.put(recipe); }
                    catch(Exception ignored){}
                }
            }
        }
        if(manifest==null||manifest.optInt("format_version",0)!=2)throw new IOException("Expected a root Bedrock format-2 manifest.json.");
        JSONObject h=manifest.getJSONObject("header");
        String uuid=UUID.fromString(h.getString("uuid")).toString();
        String title=h.optString("name","").trim();
        if(title.isEmpty()||title.length()>120)throw new IOException("Missing or invalid pack name.");
        JSONArray modules=manifest.getJSONArray("modules");
        boolean isData=false,isResource=false;
        for(int i=0;i<modules.length();i++){String type=modules.getJSONObject(i).optString("type");if("data".equals(type))isData=true;else if("resources".equals(type))isResource=true;}
        if(!isData&&!isResource)throw new IOException("Expected a data or resources module. Script packs are unsupported.");
        if(!isData)recipes=new JSONArray();if(!isResource)textures=new JSONObject();
        if(recipes.length()==0&&textures.length()==0)throw new IOException("No supported recipe or block texture found. Scripts and custom entities are not loaded.");
        JSONObject result=new JSONObject();result.put("uuid",uuid);result.put("name",title);result.put("recipes",recipes);result.put("textures",textures);
        result.put("kind",isData&&isResource?"combined":isData?"behavior":"resource");return result;
    }
    // One- or two-kind shaped/shapeless crafting recipes; shape is converted to ingredient counts.
    private static String parseRecipe(JSONObject root)throws Exception {
        JSONObject recipe=root.optJSONObject("minecraft:recipe_shapeless");
        boolean shaped=recipe==null;
        if(shaped)recipe=root.optJSONObject("minecraft:recipe_shaped");
        if(recipe==null)return null;
        JSONArray tags=recipe.optJSONArray("tags");boolean crafting=false;
        if(tags!=null)for(int i=0;i<tags.length();i++)if("crafting_table".equals(tags.getString(i)))crafting=true;
        if(!crafting)return null;
        JSONArray in;
        if(shaped){
            JSONArray pattern=recipe.getJSONArray("pattern");JSONObject keys=recipe.getJSONObject("key");
            if(pattern.length()<1||pattern.length()>3)return null;
            in=new JSONArray();
            for(int row=0;row<pattern.length();row++){
                String line=pattern.getString(row);if(line.isEmpty()||line.length()>3)return null;
                for(int col=0;col<line.length();col++){
                    String symbol=line.substring(col,col+1);if(" ".equals(symbol))continue;
                    in.put(keys.getJSONObject(symbol));
                }
            }
        }else in=recipe.getJSONArray("ingredients");
        if(in.length()<1||in.length()>9)return null;
        int item=0,count=0,extra=0,extraCount=0;
        for(int i=0;i<in.length();i++){
            JSONObject obj=in.getJSONObject(i);int v=blockId(obj.optString("item"));int c=obj.optInt("count",1);
            if(obj.has("data")||v==0||c<1||c>64)return null;
            if(item==0||item==v){item=v;count+=c;}else if(extra==0||extra==v){extra=v;extraCount+=c;}else return null;
        }
        JSONObject out=recipe.optJSONObject("result");if(out==null||out.has("data"))return null;
        int output=blockId(out.optString("item")),amount=out.optInt("count",1);
        if(output==0||item==output||extra==output||count>64||extraCount>64||amount<1||amount>64)return null;
        return item+","+count+","+output+","+amount+(extra==0?"":","+extra+","+extraCount);
    }
    private static int blockId(String id) {
        switch(id){
            case "minecraft:grass_block": return 1; case "minecraft:dirt": return 2;
            case "minecraft:stone": return 3; case "minecraft:cobblestone": return 4;
            case "minecraft:sand": return 5; case "minecraft:oak_log": return 6;
            case "minecraft:oak_leaves": return 7; case "minecraft:oak_planks": return 8;
            case "minecraft:brick_block": return 9; case "minecraft:snow": return 12;
            case "minecraft:coal_ore": return 13; case "minecraft:iron_ore": return 14;
            case "minecraft:gravel": return 15; case "minecraft:clay": return 16;
            case "minecraft:sandstone": return 17; case "minecraft:deepslate": return 18;
            case "minecraft:copper_ore": return 19; case "minecraft:moss_block": return 20;
            case "minecraft:spruce_log": return 21;case "minecraft:spruce_leaves":return 22;
            case "minecraft:birch_log":return 23;case "minecraft:birch_leaves":return 24;case "minecraft:spruce_planks":return 25;case "minecraft:birch_planks":return 26;
            case "minecraft:stone_bricks":return 27;case "minecraft:basalt":return 29;case "minecraft:granite":return 30;
            case "minecraft:gold_ore":return 31;case "minecraft:quartz_ore":return 32;case "minecraft:amethyst_block":return 33;
            case "minecraft:ice":return 34;case "minecraft:packed_ice":return 35;case "minecraft:terracotta":return 36;case "minecraft:glowstone":return 37;
            case "minecraft:kelp":return 39;case "minecraft:seagrass":return 40;
            case "minecraft:prismarine":return 46;case "minecraft:sea_lantern":return 49;
            case "minecraft:sponge":return 59;case "minecraft:wet_sponge":return 60;
            case "voxelwild:pearl":return 45;case "voxelwild:reef_brick":return 47;
            case "voxelwild:tide_crystal":return 48;case "voxelwild:driftwood":return 51;
            case "voxelwild:woven_reed":return 52;case "voxelwild:air_bell":return 53;
            case "voxelwild:dive_mask":return 54;case "voxelwild:fish":return 55;
            case "voxelwild:cured_fish":return 56;case "voxelwild:raft":return 57;
            case "voxelwild:fishing_rod":return 58;case "voxelwild:sea_salt":return 65;
            case "voxelwild:vent_stone":return 66;case "voxelwild:sinkwell":return 67;
            case "voxelwild:reef_spear":return 69;case "voxelwild:water_jar":return 70;
            case "voxelwild:sounding_compass":return 72;case "voxelwild:dive_fins":return 73;
            case "voxelwild:pressure_brick":return 74;case "voxelwild:polished_shell":return 75;
            case "voxelwild:wooden_handle":return 76;case "voxelwild:stone_pick":return 77;case "voxelwild:iron_pick":return 78;
            case "voxelwild:copper_hatchet":return 79;case "voxelwild:iron_cutlass":return 80;
            case "voxelwild:iron_ingot":return 81;case "voxelwild:copper_ingot":return 82;
            case "voxelwild:crafting_bench":return 83;case "voxelwild:field_kiln":return 84;
            case "voxelwild:sea_glass":return 85;case "voxelwild:copper_plate":return 86;case "voxelwild:gold_tile":return 87;
            case "voxelwild:shell_mosaic":return 88;case "voxelwild:reed_panel":return 89;case "voxelwild:moss_brick":return 90;
            case "voxelwild:kelp_cake":return 91;case "voxelwild:coral_mosaic":return 92;case "voxelwild:slate_tile":return 93;
            case "voxelwild:cultivator":return 94;case "voxelwild:sungrain_seeds":return 95;
            case "voxelwild:sungrain":return 96;case "voxelwild:sungrain_flatbread":return 97;
            case "voxelwild:supply_crate":return 98;case "voxelwild:camp_mat":return 99;
            case "voxelwild:reed_vest":return 100;case "voxelwild:iron_vest":return 101;case "voxelwild:hearth_tile":return 102;
            case "voxelwild:raw_game":return 107;case "voxelwild:camp_roast":return 108;case "voxelwild:speckled_hide":return 109;case "voxelwild:field_wrap":return 110;case "voxelwild:berry_preserve":return 111;case "voxelwild:trail_marker":return 112;case "voxelwild:beacon_stone":return 113;case "voxelwild:silt_brick":return 114;case "voxelwild:basalt_tile":return 115;
            default:return 0;
        }
    }
    private static int textureTile(String name){
        String[][] known={{"grass_top"},{"grass_side"},{"dirt"},{"stone"},{"cobblestone"},{"sand"},{"log_oak","oak_log"},{"log_oak_top","oak_log_top"},{"leaves_oak","oak_leaves"},{"planks_oak","oak_planks"},{"brick"},{"bedrock"},{"water_still"},{"snow"},{"coal_ore"},{"iron_ore"},{"gravel"},{"clay"},{"sandstone_normal","sandstone"},{"deepslate"},{"copper_ore"},{"moss_block"},{"log_spruce","spruce_log"},{"leaves_spruce","spruce_leaves"},{"log_birch","birch_log"},{"leaves_birch","birch_leaves"},{"planks_spruce","spruce_planks"},{"planks_birch","birch_planks"},{"stonebrick","stone_bricks"},{"sandstone_smooth"},{"basalt_side"},{"granite"},{"gold_ore"},{"quartz_ore"},{"amethyst_block"},{"ice"},{"snow_packed","packed_ice"},{"hardened_clay","terracotta"},{"glowstone"},{"sweet_berry_bush_stage3"},{"kelp"},{"seagrass"},{"amber_coral"},{"rose_coral"},{"indigo_coral"},{"spiral_shell"},{"pearl"},{"reef_stone","prismarine"},{"reef_brick"},{"tide_crystal"},{"sea_lamp","sea_lantern"},{"saltstone"},{"driftwood"},{"woven_reed"},{"air_bell"},{"dive_mask"},{"silverfin"},{"cured_fish"},{"reed_raft"},{"fishing_rod"},{"sponge"},{"wet_sponge"},{"shell_tile"},{"rope"},{"anchor"},{"barnacle_stone"},{"sea_salt"},{"vent_stone"},{"sinkwell"},{"salvage_cache"},{"reef_spear"},{"water_jar"},{"fish_jar"},{"sounding_compass"},{"dive_fins"},{"pressure_brick"},{"polished_shell"},{"wooden_handle"},{"stone_pick"},{"iron_pick"},{"copper_hatchet"},{"iron_cutlass"},{"iron_ingot"},{"copper_ingot"},{"crafting_bench"},{"field_kiln"},{"sea_glass"},{"copper_plate"},{"gold_tile"},{"shell_mosaic"},{"reed_panel"},{"moss_brick"},{"kelp_cake"},{"coral_mosaic"},{"slate_tile"},{"cultivator"},{"sungrain_seeds"},{"sungrain"},{"sungrain_flatbread"},{"supply_crate"},{"camp_mat"},{"reed_vest"},{"iron_vest"},{"hearth_tile"},{"tilled_earth"},{"crop_shoot"},{"crop_young"},{"crop_ripe"},{"raw_game"},{"camp_roast"},{"speckled_hide"},{"field_wrap"},{"berry_preserve"},{"trail_marker"},{"beacon_stone"},{"silt_brick"},{"basalt_tile"}};
        for(int i=0;i<known.length;i++)for(String k:known[i])if(k.equals(name))return i;
        return -1;
    }
    private static String decodeTexture(byte[] content){
        // Only PNG, square, bounded dimensions. The game gets canonical opaque 16x16 RGB, never paths or executable data.
        if(content.length<24||(content[0]&255)!=137||content[1]!=80||content[2]!=78||content[3]!=71)return null;
        BitmapFactory.Options bounds=new BitmapFactory.Options();bounds.inJustDecodeBounds=true;BitmapFactory.decodeByteArray(content,0,content.length,bounds);
        if(bounds.outWidth!=bounds.outHeight||bounds.outWidth<16||bounds.outWidth>512)return null;
        Bitmap b=BitmapFactory.decodeByteArray(content,0,content.length);if(b==null)return null;
        Bitmap scaled=null;try{scaled=Bitmap.createScaledBitmap(b,16,16,false);StringBuilder out=new StringBuilder(1536);
            char[] hex="0123456789abcdef".toCharArray();for(int y=0;y<16;y++)for(int x=0;x<16;x++){int p=scaled.getPixel(x,y);for(int shift:new int[]{16,8,0}){int v=(p>>shift)&255;out.append(hex[v>>4]).append(hex[v&15]);}}
            return out.toString();
        }finally{if(scaled!=null&&scaled!=b)scaled.recycle();b.recycle();}
    }
    private void launch(boolean reef) {
        if(busy||!saveWorld())return;
        try {
            StringBuilder config=new StringBuilder();
            config.append("slot=").append(current).append('\n')
                  .append("seed=").append(seed.getText().toString().trim()).append('\n')
                  .append("survival=").append(modes.getSelectedItemPosition()==1?1:0).append('\n')
                  .append("graphics=").append(graphics.getSelectedItemPosition()).append('\n')
                  .append("generator=").append(generation.getSelectedItemPosition()).append('\n')
                  .append("expedition=").append(reef?1:0).append('\n');
            Set<String> active=enabledPacks();int count=0,palette=0;TreeMap<Integer,String> tiles=new TreeMap<>();
            for(int i=0;i<packs.length();i++){
                JSONObject p=packs.getJSONObject(i);
                if(!active.contains(p.getString("uuid")))continue;
                JSONArray recipes=recipesOf(p);
                for(int j=0;j<recipes.length()&&count<128;j++,count++)config.append("recipe=").append(recipes.getString(j)).append('\n');
                if(p.optInt("palette",0)>0)palette=p.optInt("palette");
                JSONObject textures=texturesOf(p);Iterator<String> names=textures.keys();while(names.hasNext()){String k=names.next();try{int tile=Integer.parseInt(k);String rgb=textures.getString(k);if(tile>=0&&tile<117&&rgb.length()==1536)tiles.put(tile,rgb);}catch(Exception ignored){}}
            }
            config.append("palette=").append(palette).append('\n');
            for(Map.Entry<Integer,String> entry:tiles.entrySet())config.append("texture=").append(entry.getKey()).append(',').append(entry.getValue()).append('\n');
            android.util.AtomicFile file=new android.util.AtomicFile(new File(getFilesDir(),"launch.txt"));
            FileOutputStream out=null;
            try {out=file.startWrite();out.write(config.toString().getBytes(StandardCharsets.UTF_8));file.finishWrite(out);}
            catch(IOException e){if(out!=null)file.failWrite(out);throw e;}
            prefs.edit().putBoolean(key("launched"),true).apply();
            startActivity(new Intent(this,MainActivity.class));
        } catch(Exception e){status.setText("Could not launch world: "+e.getMessage());}
    }
    @Override protected void onResume(){super.onResume();if(details!=null){refreshWorldPicker();seed.setEnabled(!worldSave().exists()&&!prefs.getBoolean(key("launched"),false));modes.setEnabled(!locked());generation.setEnabled(!locked());refreshDetails();if(activeTab==2)refreshLocker();if(activeTab==1)refreshWorldList();if(activeTab==3)refreshDownloads();}}
}
