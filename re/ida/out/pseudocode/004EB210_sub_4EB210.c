int __usercall sub_4EB210@<eax>(_DWORD *a1@<eax>, int a2@<edx>, int a3@<ebx>)
{
  char *v3; // edi
  char *v4; // esi
  char v5; // al
  char v6; // al
  char *v7; // esi
  char *v8; // edi
  char v9; // al
  char v10; // al
  const char *v11; // eax

  *a1 = 0;
  a1[1] = a3;
  a1[3] = 0;
  if ( a2 != 0 )
  {
    a1[4] = 0;
    a1[2] = a2;
    return 0;
  }
  v3 = byte_8218B8;
  v4 = (char *)sub_4FC9D0();
  do
  {
    v5 = *v4;
    *v3 = *v4;
    if ( v5 == 0 )
      break;
    v6 = v4[1];
    v4 += 2;
    v3[1] = v6;
    v3 += 2;
  }
  while ( v6 != 0 );
  v7 = aDataCarpTxt;
  sub_4A0540();
  v8 = &byte_8218B8[strlen(byte_8218B8)];
  do
  {
    v9 = *v7;
    *v8 = *v7;
    if ( v9 == 0 )
      break;
    v10 = v7[1];
    v7 += 2;
    v8[1] = v10;
    v8 += 2;
  }
  while ( v10 != 0 );
  a1[4] = fopen_();
  if ( a1[4] != 0 )
    return 0;
  if ( strrchr_() != 0 )
    v11 = (const char *)(strrchr_() + 1);
  else
    v11 = aNfs4FrontendMe_1;
  sub_4010E0("AMF=%d %s(%d) '%s'.\n", 50, v11, 1114, byte_8218B8);
  return -1;
}
