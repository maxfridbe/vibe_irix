"""Exercise the production naming policy against a provider that appends .txt."""
from pathlib import Path
import subprocess
import tempfile
import unittest
ROOT=Path(__file__).resolve().parents[1]
class DocumentNamesTest(unittest.TestCase):
    def test_provider_suffix_repair_and_failure(self):
        with tempfile.TemporaryDirectory() as directory:
            work=Path(directory)
            source=work/'NamesProbe.java'
            source.write_text('''package org.vibe.irix;
import java.util.*;
public class NamesProbe {
 static class Provider implements DocumentNames.Provider {
  Map<String,String> files=new HashMap<>();int next=0;boolean refuses=false;
  public String create(String mime,String name){String id="id"+(++next);files.put(id,name+".txt");return id;}
  public String rename(String id,String name){if(!refuses)files.put(id,name);return id;}
  public String name(String id){return files.get(id);}
  public void delete(String id){files.remove(id);}
 }
 public static void main(String[] args) throws Exception {
  Provider generic=new Provider(){
   public String create(String mime,String name){
    if(!mime.equals("application/octet-stream"))throw new IllegalArgumentException("unsupported MIME");
    return super.create(mime,name);
   }
  };
  String created=DocumentNames.create(generic,"application/javascript","sample.js");
  if(!"sample.js".equals(generic.name(created)))throw new AssertionError("Missing MIME fallback");
  Provider p=new Provider();
  for(String name:new String[]{"Database.js","sqlite.wasm"}) {
   String id=DocumentNames.create(p,"text/plain",name);
   if(!name.equals(p.name(id)))throw new AssertionError("Extension not repaired");
  }
  String legacy=p.create("text/plain","old.js");
  if(!DocumentNames.exact(p,legacy,"old.js").equals(legacy))throw new AssertionError("Legacy document replaced");
  if(!p.name(legacy).equals("old.js"))throw new AssertionError("Legacy name not repaired");
  int before=p.files.size();p.refuses=true;
  try{DocumentNames.create(p,"text/plain","broken.js");throw new AssertionError("Wrong name accepted");}
  catch(java.io.IOException expected){}
  if(p.files.size()!=before)throw new AssertionError("Empty retry files leaked");
 }
}''')
            subprocess.run(['javac','--release','8','-Xlint:-options','-d',str(work),str(ROOT/'android/java/org/vibe/irix/DocumentNames.java'),str(source)],check=True)
            subprocess.run(['java','-cp',str(work),'org.vibe.irix.NamesProbe'],check=True)
if __name__=='__main__':unittest.main()
