package org.vibe.irix;

import java.io.IOException;

/** Never accept a provider-appended extension as successful file creation. */
final class DocumentNames {
    interface Provider {
        String create(String mime,String name) throws Exception;
        String rename(String file,String name) throws Exception;
        String name(String file) throws Exception;
        void delete(String file) throws Exception;
    }
    static String exact(Provider provider,String file,String name) throws Exception {
        if(file==null)throw new IOException("Document provider returned no file");
        if(name.equals(provider.name(file)))return file;
        String renamed=provider.rename(file,name);
        if(renamed==null||!name.equals(provider.name(renamed)))throw new IOException("Document provider did not preserve filename: "+name);
        return renamed;
    }
    static String create(Provider provider,String mime,String name) throws Exception {
        Exception failure=null;
        for(String type:new String[]{mime,"application/octet-stream"}) {
            String file=null;
            try {
                file=provider.create(type,name);
                if(file==null)throw new IOException("Document provider returned no file");
                if(!name.equals(provider.name(file))) {
                    String renamed=provider.rename(file,name);
                    if(renamed!=null)file=renamed;
                }
                if(!name.equals(provider.name(file)))throw new IOException("Document provider did not preserve filename: "+name);
                return file;
            }
            catch(Exception error) {
                failure=error;
                // Only this newly created, empty file may be removed for retry.
                if(file!=null)provider.delete(file);
            }
        }
        throw new IOException("Cannot create exact filename "+name,failure);
    }
}
