int __usercall sub_475900@<eax>(_BYTE *a1@<eax>)
{
  char *v1; // esi
  char *v2; // edi
  char v3; // al
  char v4; // al
  char *v5; // edi
  char *v6; // esi
  char v7; // al
  char v8; // al
  char v10; // [esp+200h] [ebp-120h] BYREF
  int v11; // [esp+300h] [ebp-20h]
  _BYTE *v12; // [esp+304h] [ebp-1Ch]
  int v13; // [esp+308h] [ebp-18h]
  int v14; // [esp+30Ch] [ebp-14h]
  int v15; // [esp+310h] [ebp-10h]
  int v16; // [esp+314h] [ebp-Ch]
  int v17; // [esp+318h] [ebp-8h]
  int v18; // [esp+31Ch] [ebp-4h]

  v12 = a1;
  v1 = a1;
  v2 = &v10;
  do
  {
    v3 = *v1;
    *v2 = *v1;
    if ( v3 == 0 )
      break;
    v4 = v1[1];
    v1 += 2;
    v2[1] = v4;
    v2 += 2;
  }
  while ( v4 != 0 );
  v18 = strrchr_() + 1;
  v5 = (char *)v18;
  v6 = aCarpTxt;
  do
  {
    v7 = *v6;
    *v5 = *v6;
    if ( v7 == 0 )
      break;
    v8 = v6[1];
    v6 += 2;
    v5[1] = v8;
    v5 += 2;
  }
  while ( v8 != 0 );
  v13 = fopen_();
  v11 = fopen_();
  fseek_();
  v14 = ftell_();
  fseek_();
  v15 = ftell_();
  fseek_();
  do
  {
    v16 = fread_(v11, 1);
    if ( v16 == 0 )
      break;
    v17 = fwrite_(v13, 1);
  }
  while ( v16 == 512 );
  fclose_();
  fseek_();
  sub_4758C0();
  fseek_();
  sub_4758C0();
  return fclose_();
}
