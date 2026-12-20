package com.example.rustvoxelsandbox;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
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
    private Spinner worlds, modes, graphics, builds;
    private EditText name, seed;
    private TextView details, status;
    private Button play;
    private int current = 0;
    private JSONArray packs = new JSONArray();

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        prefs = getSharedPreferences("launcher_v1", MODE_PRIVATE);
        try { packs = new JSONArray(prefs.getString("packs", "[]")); } catch (Exception ignored) {}
        current = Math.max(0, Math.min(SLOTS - 1, prefs.getInt("slot", 0)));
        buildUi();
        readWorld();
    }
    private int dp(int n) { return Math.round(n * getResources().getDisplayMetrics().density); }
    private TextView label(String text, int sp) {
        TextView v = new TextView(this); v.setText(text); v.setTextSize(sp);
        v.setTextColor(Color.rgb(233, 239, 226)); return v;
    }
    private void addLabel(LinearLayout root, String text) {
        TextView v = label(text, 14); v.setPadding(0,dp(12),0,dp(4)); root.addView(v);
    }
    private Spinner spinner(LinearLayout root, String[] items) {
        Spinner s = new Spinner(this);
        ArrayAdapter<String> a = new ArrayAdapter<>(this, android.R.layout.simple_spinner_item,items);
        a.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item);
        s.setAdapter(a); root.addView(s); return s;
    }
    private EditText field(LinearLayout root, String hint) {
        EditText v=new EditText(this); v.setSingleLine(); v.setHint(hint);
        v.setTextColor(Color.WHITE); v.setHintTextColor(Color.LTGRAY); root.addView(v); return v;
    }
    private Button button(LinearLayout root, String text, View.OnClickListener listener) {
        Button b=new Button(this); b.setText(text); b.setAllCaps(false); b.setMinHeight(dp(48));
        b.setOnClickListener(listener); root.addView(b); return b;
    }
    private String key(String suffix) { return "world_" + current + "_" + suffix; }
    private void buildUi() {
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true); scroll.setBackgroundColor(Color.rgb(24,33,28));
        LinearLayout root = new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL);
        root.setPadding(dp(22),dp(20),dp(22),dp(26)); scroll.addView(root);
        TextView title=label("Voxelwild",32); title.setTypeface(null,1); root.addView(title);
        root.addView(label("Game launcher · local worlds and packs",16));
        addLabel(root,"Game version");
        builds=spinner(root,new String[]{"Installed Voxelwild " + "0.6.0",
            "Browse Voxelwild updates and previous builds"});
        addLabel(root,"World");
        String[] names = new String[SLOTS];
        for (int i=0;i<SLOTS;i++) names[i] = "World " + (i+1);
        worlds=spinner(root,names); worlds.setSelection(current);
        name=field(root,"World name");
        seed=field(root,"World seed (0–4294967295)");
        seed.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
        addLabel(root,"Game mode");
        modes=spinner(root,new String[]{"Creative — unlimited blocks","Survival — collect and spend blocks"});
        addLabel(root,"Graphics");
        graphics=spinner(root,new String[]{"Comfort — fixed 3-chunk distance","Low — fixed 2-chunk distance","Adaptive — variable distance"});
        details=label("",15); root.addView(details);
        button(root,"Import behavior pack (.mcpack / .zip)",v -> openPack());
        button(root,"Manage packs for this world",v -> choosePacks());
        play=button(root,"PLAY WORLD",v -> launch());
        button(root,"Version manager / update downloads",v -> versionManager());
        button(root,"Export world backup",v -> exportWorld());
        button(root,"Restore backup into empty world",v -> restoreWorld());
        status=label("",14); root.addView(status);
        worlds.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener() {
            public void onItemSelected(AdapterView<?> a, View v,int position,long id) {
                if(position!=current) { if(!saveWorld()) { worlds.setSelection(current); return; } current=position; readWorld(); }
            }
            public void onNothingSelected(AdapterView<?> a) {}
        });
        builds.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            public void onItemSelected(AdapterView<?> a,View v,int p,long id) {
                if(p==1) { versionManager(); builds.setSelection(0); }
            }
            public void onNothingSelected(AdapterView<?> a) {}
        });
        setContentView(scroll);
    }
    private File worldSave() {
        return new File(getFilesDir(), current==0 ? "world.ron" : "world_" + current + ".ron");
    }
    private void readWorld() {
        name.setText(prefs.getString(key("name"),"World " + (current+1)));
        seed.setText(prefs.getString(key("seed"),String.valueOf(20260L + current * 7919L)));
        seed.setEnabled(!worldSave().exists()&&!prefs.getBoolean(key("launched"),false));
        modes.setSelection(prefs.getInt(key("mode"),0)==1?1:0);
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
            .putInt(key("graphics"),graphics.getSelectedItemPosition()).commit();
    }
    private Set<String> enabledPacks() { return new HashSet<>(prefs.getStringSet(key("packs"),Collections.emptySet())); }
    private void refreshDetails() {
        details.setText((worldSave().exists()?"Saved world · seed and mode locked":"New world · choose seed and mode")
            + "\nBehavior packs: " + enabledPacks().size() + " enabled / " + packs.length() + " imported");
    }
    private void versionManager() {
        status.setText("Loading version history…");
        new Thread(() -> {
            java.net.HttpURLConnection connection=null;
            try {
                connection=(java.net.HttpURLConnection)new java.net.URL(API).openConnection();
                connection.setConnectTimeout(8000);connection.setReadTimeout(8000);
                connection.setRequestProperty("Accept","application/vnd.github+json");
                connection.setRequestProperty("User-Agent","Voxelwild-Launcher/0.6");
                if(connection.getResponseCode()!=200)throw new IOException("GitHub returned "+connection.getResponseCode());
                JSONArray releases;
                try(InputStream input=connection.getInputStream()){releases=new JSONArray(new String(limitedRead(input,1024*1024),StandardCharsets.UTF_8));}
                ArrayList<String> titles=new ArrayList<>(),links=new ArrayList<>();
                String prefix=RELEASES+"/download/";
                for(int i=0;i<releases.length();i++){
                    JSONObject release=releases.getJSONObject(i);
                    if(release.optBoolean("draft")||release.optBoolean("prerelease"))continue;
                    JSONArray assets=release.optJSONArray("assets");if(assets==null)continue;
                    for(int k=0;k<assets.length();k++){
                        JSONObject asset=assets.getJSONObject(k);String link=asset.optString("browser_download_url");
                        if(!"voxelwild-android.apk".equals(asset.optString("name"))||!link.startsWith(prefix)
                           ||!link.endsWith("/voxelwild-android.apk")||asset.optLong("size",Long.MAX_VALUE)>=2000000000L)continue;
                        titles.add(release.optString("name",release.optString("tag_name"))+" · "+(asset.optLong("size")/1000000L)+" MB");
                        links.add(link);break;
                    }
                }
                runOnUiThread(()->{
                    if(isFinishing())return;
                    status.setText("Choose a released Voxelwild APK. Android manages installation.");
                    if(titles.isEmpty()){browse(RELEASES);return;}
                    new AlertDialog.Builder(this).setTitle("Released Voxelwild versions")
                        .setItems(titles.toArray(new String[0]),(dialog,which)->{
                            new AlertDialog.Builder(this).setTitle("Download "+titles.get(which))
                                .setMessage("Android installs APKs manually. Older versions or differently signed builds may not install over this version. Do not uninstall a world you need to preserve.")
                                .setPositiveButton("Open download",(d,w)->browse(links.get(which)))
                                .setNegativeButton("Cancel",null).show();
                        }).setNeutralButton("All release notes",(dialog,which)->browse(RELEASES))
                        .setNegativeButton("Close",null).show();
                });
            }catch(Exception ex){runOnUiThread(()->{if(!isFinishing()){status.setText("Version history unavailable. Opening the official release list.");browse(RELEASES);}});}
            finally{if(connection!=null)connection.disconnect();}
        }).start();
    }
    private void browse(String url) {
        try { startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse(url))); }
        catch(Exception e){status.setText("No web browser is available. Releases: "+url);}
    }
    private void exportWorld() {
        if(!saveWorld())return;
        if(!worldSave().isFile()){status.setText("Play this world and let it save before exporting.");return;}
        try{
            JSONObject meta=new JSONObject();
            meta.put("format",1);meta.put("name",name.getText().toString().trim());
            meta.put("seed",seed.getText().toString().trim());meta.put("mode",modes.getSelectedItemPosition());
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
                        zip.putNextEntry(new ZipEntry("profile.json"));zip.write(profile.getBytes(StandardCharsets.UTF_8));zip.closeEntry();
                        zip.putNextEntry(new ZipEntry("world.ron"));zip.write(world);zip.closeEntry();
                    }
                }
                runOnUiThread(()->status.setText("World backup exported. Packs must be imported separately."));
            }catch(Exception e){runOnUiThread(()->status.setText("Export failed: "+e.getMessage()));}
        }).start();
    }
    private void restoreWorld() {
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
        play.setEnabled(false);worlds.setEnabled(false);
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
                String n=meta.getString("name"),seedText=meta.getString("seed");long seedValue=Long.parseLong(seedText);int mode=meta.getInt("mode");
                if(n.trim().isEmpty()||n.length()>60||seedValue<0||seedValue>4294967295L||mode<0||mode>1)throw new IOException("Invalid world profile.");
                // No paths from the archive are used for filesystem operations.
                File dest=new File(getFilesDir(),slot==0?"world.ron":"world_"+slot+".ron");
                if(dest.exists()||prefs.getBoolean("world_"+slot+"_launched",false))throw new IOException("Destination slot is no longer empty.");
                android.util.AtomicFile atomic=new android.util.AtomicFile(dest);FileOutputStream output=null;
                try{output=atomic.startWrite();output.write(world);atomic.finishWrite(output);}
                catch(IOException ex){if(output!=null)atomic.failWrite(output);throw ex;}
                String k="world_"+slot+"_";
                if(!prefs.edit().putString(k+"name",n).putString(k+"seed",seedText).putInt(k+"mode",mode).putBoolean(k+"launched",true).commit())throw new IOException("Backup saved but profile settings could not be persisted.");
                runOnUiThread(()->{play.setEnabled(true);worlds.setEnabled(true);readWorld();status.setText("Backup restored into an unused slot.");});
            }catch(Exception e){runOnUiThread(()->{play.setEnabled(true);worlds.setEnabled(true);status.setText("Restore failed: "+e.getMessage());});}
        }).start();
    }
    private void openPack() {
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
        play.setEnabled(false); worlds.setEnabled(false); status.setText("Reading pack…");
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
                        if(pack.getJSONArray("recipes").length()>0)enabled.add(id);else enabled.remove(id);
                        prefs.edit().putStringSet(key("packs"),enabled).apply(); refreshDetails();
                        status.setText("Imported "+pack.getString("name")+": "+pack.getJSONArray("recipes").length()+" supported recipes. Other content is not executed.");
                    } catch(Exception e){status.setText("Import failed: "+e.getMessage());}
                    play.setEnabled(true); worlds.setEnabled(true);
                });
            } catch(Exception e){runOnUiThread(() -> {status.setText("Import rejected: "+e.getMessage());play.setEnabled(true); worlds.setEnabled(true);});}
        }).start();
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
        JSONObject manifest=null;
        JSONArray recipes=new JSONArray();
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
        boolean isData=false; for(int i=0;i<modules.length();i++)if("data".equals(modules.getJSONObject(i).optString("type")))isData=true;
        if(!isData)throw new IOException("This is not a data behavior pack.");
        JSONObject result=new JSONObject();result.put("uuid",uuid);result.put("name",title);result.put("recipes",recipes);return result;
    }
    // Only single-kind shapeless block recipes with a single block result are supported.
    private static String parseRecipe(JSONObject root)throws Exception {
        JSONObject recipe=root.optJSONObject("minecraft:recipe_shapeless");if(recipe==null)return null;
        JSONArray tags=recipe.optJSONArray("tags");boolean crafting=false;
        if(tags!=null)for(int i=0;i<tags.length();i++)if("crafting_table".equals(tags.getString(i)))crafting=true;
        if(!crafting)return null;
        JSONArray in=recipe.getJSONArray("ingredients"); if(in.length()<1||in.length()>9)return null;
        int item=0,count=0;
        for(int i=0;i<in.length();i++){
            JSONObject obj=in.getJSONObject(i);int v=blockId(obj.optString("item"));int c=obj.optInt("count",1);
            if(obj.has("data")||v==0||c<1||c>64||(item!=0&&item!=v))return null;item=v;count+=c;
        }
        JSONObject out=recipe.optJSONObject("result");if(out==null||out.has("data"))return null;
        int output=blockId(out.optString("item")),amount=out.optInt("count",1);
        if(output==0||item==output||count>64||amount<1||amount>64)return null;
        return item+","+count+","+output+","+amount;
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
            default:return 0;
        }
    }
    private void choosePacks() {
        if(packs.length()==0){status.setText("Import a pack first.");return;}
        String[] names=new String[packs.length()]; boolean[] selected=new boolean[packs.length()];
        Set<String> chosen=enabledPacks();
        for(int i=0;i<names.length;i++){JSONObject p=packs.optJSONObject(i);names[i]=p.optString("name")+" ("+p.optJSONArray("recipes").length()+" recipes)";selected[i]=chosen.contains(p.optString("uuid"));}
        new AlertDialog.Builder(this).setTitle("Behavior packs for this world")
            .setMultiChoiceItems(names,selected,(dialog,i,on)->selected[i]=on)
            .setPositiveButton("Save",(dialog,which)->{
                Set<String> next=new HashSet<>();
                for(int i=0;i<selected.length;i++)if(selected[i]&&packs.optJSONObject(i).optJSONArray("recipes").length()>0)next.add(packs.optJSONObject(i).optString("uuid"));
                prefs.edit().putStringSet(key("packs"),next).apply();refreshDetails();
            }).setNegativeButton("Cancel",null).show();
    }
    private void launch() {
        if(!saveWorld())return;
        try {
            StringBuilder config=new StringBuilder();
            config.append("slot=").append(current).append('\n')
                  .append("seed=").append(seed.getText().toString().trim()).append('\n')
                  .append("survival=").append(modes.getSelectedItemPosition()==1?1:0).append('\n')
                  .append("graphics=").append(graphics.getSelectedItemPosition()).append('\n');
            Set<String> active=enabledPacks();int count=0;
            for(int i=0;i<packs.length();i++){
                JSONObject p=packs.getJSONObject(i);
                if(!active.contains(p.getString("uuid")))continue;
                JSONArray recipes=p.getJSONArray("recipes");
                for(int j=0;j<recipes.length()&&count<128;j++,count++)config.append("recipe=").append(recipes.getString(j)).append('\n');
            }
            android.util.AtomicFile file=new android.util.AtomicFile(new File(getFilesDir(),"launch.txt"));
            FileOutputStream out=null;
            try {out=file.startWrite();out.write(config.toString().getBytes(StandardCharsets.UTF_8));file.finishWrite(out);}
            catch(IOException e){if(out!=null)file.failWrite(out);throw e;}
            prefs.edit().putBoolean(key("launched"),true).apply();
            startActivity(new Intent(this,MainActivity.class));
        } catch(Exception e){status.setText("Could not launch world: "+e.getMessage());}
    }
    @Override protected void onResume(){super.onResume();if(details!=null){seed.setEnabled(!worldSave().exists()&&!prefs.getBoolean(key("launched"),false));modes.setEnabled(!worldSave().exists()&&!prefs.getBoolean(key("launched"),false));refreshDetails();}}
}