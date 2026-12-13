// string '%sreplay.rp4' @ 00596261
int __usercall sub_4858B0@<eax>(const char *a1@<eax>)
{
  const char *v1; // eax
  const char *v2; // eax
  int result; // eax
  int v4; // ecx
  const char *v5; // [esp-8h] [ebp-214h]
  int v6[64]; // [esp+0h] [ebp-20Ch] BYREF
  char v7[256]; // [esp+100h] [ebp-10Ch] BYREF
  int v8; // [esp+200h] [ebp-Ch]
  const char *v9; // [esp+204h] [ebp-8h]
  int v10; // [esp+208h] [ebp-4h]

  v9 = a1;
  v1 = (const char *)sub_4FC9D0();
  sprintf_(v7, "%sreplay.rp4", v1);
  v5 = v9;
  v2 = (const char *)sub_4FC9D0();
  sprintf_(v6, "%sSaves\\%s.%s", v2, v5, aRp4);
  result = sub_547DE0();
  if ( result != 0 )
  {
    v10 = sub_548540(v6[0]);
    if ( v10 != 0 )
    {
      sub_545940();
      v8 = sub_551720();
      sub_545B30(v4);
      sub_485970();
      return 1;
    }
    else
    {
      return 0;
    }
  }
  return result;
}
