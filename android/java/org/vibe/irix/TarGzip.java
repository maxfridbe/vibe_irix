package org.vibe.irix;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.Arrays;
import java.util.zip.GZIPOutputStream;

/** Streaming ustar writer for diagnostic files, including binary tombstones. */
final class TarGzip implements AutoCloseable {
    private final GZIPOutputStream output;
    TarGzip(OutputStream output) throws IOException {this.output=new GZIPOutputStream(output);}
    void add(String name,File file) throws IOException {
        byte[] encoded=name.getBytes(StandardCharsets.UTF_8);
        if(encoded.length>100||name.contains("/")||name.equals("..")) throw new IOException("Invalid report name: "+name);
        byte[] header=new byte[512];System.arraycopy(encoded,0,header,0,encoded.length);
        octal(header,100,8,0600);octal(header,108,8,0);octal(header,116,8,0);
        long size=file.length();octal(header,124,12,size);octal(header,136,12,file.lastModified()/1000);
        Arrays.fill(header,148,156,(byte)' ');header[156]='0';
        byte[] magic="ustar\00000".getBytes(StandardCharsets.US_ASCII);System.arraycopy(magic,0,header,257,magic.length);
        long sum=0;for(byte b:header)sum+=b&255;
        octal(header,148,7,sum);header[155]=' ';output.write(header);
        try(InputStream input=new FileInputStream(file)) {
            byte[] buffer=new byte[8192];long remaining=size;
            while(remaining>0) {int count=input.read(buffer,0,(int)Math.min(buffer.length,remaining));if(count<0)throw new EOFException("Report changed while archiving");output.write(buffer,0,count);remaining-=count;}
        }
        output.write(new byte[(int)((512-size%512)%512)]);
    }
    private static void octal(byte[] header,int offset,int width,long value) throws IOException {
        String digits=Long.toOctalString(value);
        if(value<0||digits.length()>=width)throw new IOException("Report exceeds tar field capacity");
        Arrays.fill(header,offset,offset+width-1,(byte)'0');
        byte[] bytes=digits.getBytes(StandardCharsets.US_ASCII);System.arraycopy(bytes,0,header,offset+width-1-bytes.length,bytes.length);
    }
    @Override public void close() throws IOException {try {output.write(new byte[1024]);}finally{output.close();}}
}
