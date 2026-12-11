const char *__userpurge sub_412A00@<eax>(
        const char *result@<eax>,
        const char *a2@<edx>,
        int a3@<ecx>,
        int a4@<ebx>,
        int a5)
{
  char *v5; // esi
  char *v6; // edi
  char v7; // al
  char v8; // al
  unsigned __int64 v9; // rax
  unsigned int v10; // ecx
  const char *v11; // eax
  unsigned __int64 v12; // rax
  unsigned int v13; // ecx
  unsigned __int64 v14; // rax
  unsigned int v15; // ecx
  const char *v16; // eax
  const char *v17; // [esp-4h] [ebp-226h]
  const char *v18; // [esp-4h] [ebp-226h]
  _BYTE v19[260]; // [esp+0h] [ebp-222h] BYREF
  _DWORD v20[84]; // [esp+104h] [ebp-11Eh] BYREF
  char v21[16]; // [esp+254h] [ebp+32h] BYREF
  const char *v22; // [esp+264h] [ebp+42h]
  int v23; // [esp+268h] [ebp+46h]
  int v24; // [esp+26Ch] [ebp+4Ah]
  int v25; // [esp+270h] [ebp+4Eh]
  int v26; // [esp+274h] [ebp+52h]
  int v27; // [esp+278h] [ebp+56h]
  int v28; // [esp+27Ch] [ebp+5Ah]
  int v29; // [esp+280h] [ebp+5Eh]
  int v30; // [esp+284h] [ebp+62h]
  int i; // [esp+288h] [ebp+66h]
  int v32; // [esp+28Ch] [ebp+6Ah]
  int v33; // [esp+290h] [ebp+6Eh]
  int v34; // [esp+294h] [ebp+72h] BYREF
  const char *v35; // [esp+29Ch] [ebp+7Ah]

  v35 = result;
  v22 = a2;
  v23 = a4;
  v24 = a3;
  qmemcpy(&v20[65], &off_5ACE28, 48);
  qmemcpy(&v20[77], &off_5ACE58, 28);
  if ( dword_5AEBF4 != 0 )
  {
    v27 = v23;
    dword_5CCB98[9 * a5] = v24;
    sprintf_(v19, "%s%s.viv", v22, v35);
    if ( (dword_7C3C10 == 0 || dword_7C3C10 == 5 || dword_7C3C10 == 3 || dword_7C3C10 == 4)
      && (dword_7C4CE4 == 0 || dword_7C4CE4 == 5) )
    {
      v5 = aB;
    }
    else
    {
      v5 = (char *)v20[dword_7C3C10 + 77];
    }
    v6 = v21;
    do
    {
      v7 = *v5;
      *v6 = *v5;
      if ( v7 == 0 )
        break;
      v8 = v5[1];
      v5 += 2;
      v6[1] = v8;
      v6 += 2;
    }
    while ( v8 != 0 );
    if ( dword_7C4CE4 < 10 )
    {
      if ( sub_547DE0() != 0 )
      {
        v12 = sub_5474D8(100, 0);
        if ( (unsigned int)(v12 % v13) < 0xF )
          v27 = 99;
        v14 = sub_5474D8(100, 0);
        if ( (unsigned int)(v14 % v15) > 0x32 && dword_5CCDF8 == 0 )
        {
          sprintf_(v20, "%sIPspchA%s.viv", v22, v21);
          if ( sub_547DE0() != 0 )
          {
            sprintf_(v19, "%sIPspchA%s.viv", v22, v21);
            dword_5CCDF8 = 1;
          }
        }
      }
      else
      {
        v16 = (const char *)sub_4FC9D0(v21);
        sprintf_(v19, "%sIPspchN%s.viv", v16, v18);
      }
    }
    else if ( sub_547DE0() != 0 )
    {
      v9 = sub_5474D8(100, 0);
      if ( (unsigned int)(v9 % v10) < 0xF )
        v27 = 99;
    }
    else
    {
      v11 = (const char *)sub_4FC9D0(v21);
      sprintf_(v19, "%sIPspch%s.viv", v11, v17);
    }
    v32 = sub_510620();
    sprintf_(v19, aIpspchBnk);
    sub_510890(&v34, v19);
    if ( v34 != 0 )
    {
      v25 = sub_545990();
      fseek_();
      fread_(v33, v34);
      v29 = sub_548230();
      if ( v29 == 7 )
      {
        sub_548280();
        v26 = sub_545990();
        sub_5482B0();
        sub_545B30();
        v25 = v26;
      }
      dword_5CF098[3 * v24] = v28;
      dword_5CF0A0[3 * v24] = v25;
      for ( i = 0; i < 4; ++i )
      {
        if ( v27 == 99 )
          sprintf_(v19, "NCCop%d.pat", i);
        else
          sprintf_(v19, "%sCop%d.pat", (const char *)v20[v23 + 65], i);
        sub_510890(&v34, v19);
        if ( v34 == 0 )
          break;
        v25 = sub_545990();
        fseek_();
        fread_(v33, v34);
        v29 = sub_548380();
        if ( v29 == 7 )
        {
          sub_548440();
          v26 = sub_545990();
          sub_5484B0();
          sub_545B30();
          v25 = v26;
        }
        dword_5CCB9C[9 * a5 + 2 * i] = v30;
        dword_5CCBA0[9 * a5 + 2 * i] = v25;
      }
    }
    return (const char *)sub_510850();
  }
  return result;
}
