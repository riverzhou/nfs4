int sub_4C70A0()
{
  CHAR *v0; // edi
  CHAR *v1; // esi
  CHAR v2; // al
  CHAR v3; // al
  CHAR *v4; // edi
  CHAR *v5; // esi
  CHAR v6; // al
  CHAR v7; // al
  int v8; // eax
  int v9; // eax
  int v12; // eax
  int v13; // eax
  int v14; // eax
  int v15; // eax
  int v16; // eax
  int v17; // eax
  int v20; // eax
  int v21; // eax
  int v22; // edx
  int v23; // ecx
  int v24; // eax
  int v25; // edx
  int v26; // eax
  int v27; // edx
  int v28; // eax
  int v29; // ecx
  int v30; // eax
  int v31; // ecx
  int v32; // eax
  int v33; // eax
  int v34; // eax
  int v35; // eax
  int v36; // eax
  int v37; // eax
  int v38; // eax
  int v39; // eax
  int v42; // eax
  int v43; // eax
  CHAR v47[256]; // [esp+0h] [ebp-451Ah] BYREF
  CHAR v48[256]; // [esp+100h] [ebp-441Ah] BYREF
  CHAR v49[256]; // [esp+200h] [ebp-431Ah] BYREF
  CHAR v50[256]; // [esp+300h] [ebp-421Ah] BYREF
  CHAR v51[256]; // [esp+400h] [ebp-411Ah] BYREF
  CHAR ReturnedString[256]; // [esp+500h] [ebp-401Ah] BYREF
  CHAR v53[256]; // [esp+600h] [ebp-3F1Ah] BYREF
  CHAR v54[256]; // [esp+700h] [ebp-3E1Ah] BYREF
  CHAR v55[256]; // [esp+800h] [ebp-3D1Ah] BYREF
  CHAR v56[256]; // [esp+900h] [ebp-3C1Ah] BYREF
  CHAR v57[256]; // [esp+A00h] [ebp-3B1Ah] BYREF
  CHAR v58[256]; // [esp+B00h] [ebp-3A1Ah] BYREF
  CHAR v59[256]; // [esp+C00h] [ebp-391Ah] BYREF
  CHAR v60[256]; // [esp+D00h] [ebp-381Ah] BYREF
  CHAR v61[256]; // [esp+E00h] [ebp-371Ah] BYREF
  CHAR v62[256]; // [esp+F00h] [ebp-361Ah] BYREF
  CHAR v63[256]; // [esp+1000h] [ebp-351Ah] BYREF
  CHAR v64[256]; // [esp+1100h] [ebp-341Ah] BYREF
  CHAR v65[256]; // [esp+1200h] [ebp-331Ah] BYREF
  CHAR v66[256]; // [esp+1300h] [ebp-321Ah] BYREF
  CHAR v67[256]; // [esp+1400h] [ebp-311Ah] BYREF
  CHAR v68[256]; // [esp+1500h] [ebp-301Ah] BYREF
  CHAR v69[256]; // [esp+1600h] [ebp-2F1Ah] BYREF
  CHAR AppName[256]; // [esp+1700h] [ebp-2E1Ah] BYREF
  CHAR v71[256]; // [esp+1800h] [ebp-2D1Ah] BYREF
  CHAR v72[256]; // [esp+1900h] [ebp-2C1Ah] BYREF
  CHAR v73[256]; // [esp+1A00h] [ebp-2B1Ah] BYREF
  CHAR v74[256]; // [esp+1B00h] [ebp-2A1Ah] BYREF
  CHAR v75[256]; // [esp+1C00h] [ebp-291Ah] BYREF
  CHAR v76[256]; // [esp+1D00h] [ebp-281Ah] BYREF
  CHAR v77[256]; // [esp+1E00h] [ebp-271Ah] BYREF
  CHAR v78[256]; // [esp+1F00h] [ebp-261Ah] BYREF
  CHAR v79[256]; // [esp+2000h] [ebp-251Ah] BYREF
  CHAR v80[256]; // [esp+2100h] [ebp-241Ah] BYREF
  CHAR v81[256]; // [esp+2200h] [ebp-231Ah] BYREF
  CHAR v82[256]; // [esp+2300h] [ebp-221Ah] BYREF
  CHAR v83[256]; // [esp+2400h] [ebp-211Ah] BYREF
  CHAR v84[256]; // [esp+2500h] [ebp-201Ah] BYREF
  CHAR v85[256]; // [esp+2600h] [ebp-1F1Ah] BYREF
  CHAR v86[256]; // [esp+2700h] [ebp-1E1Ah] BYREF
  CHAR v87[256]; // [esp+2800h] [ebp-1D1Ah] BYREF
  CHAR v88[256]; // [esp+2900h] [ebp-1C1Ah] BYREF
  CHAR v89[256]; // [esp+2A00h] [ebp-1B1Ah] BYREF
  CHAR v90[256]; // [esp+2B00h] [ebp-1A1Ah] BYREF
  CHAR v91[256]; // [esp+2C00h] [ebp-191Ah] BYREF
  CHAR v92[256]; // [esp+2D00h] [ebp-181Ah] BYREF
  CHAR v93[256]; // [esp+2E00h] [ebp-171Ah] BYREF
  CHAR v94[256]; // [esp+2F00h] [ebp-161Ah] BYREF
  CHAR v95[256]; // [esp+3000h] [ebp-151Ah] BYREF
  CHAR v96[256]; // [esp+3100h] [ebp-141Ah] BYREF
  CHAR v97[256]; // [esp+3200h] [ebp-131Ah] BYREF
  CHAR v98[256]; // [esp+3300h] [ebp-121Ah] BYREF
  CHAR v99[256]; // [esp+3400h] [ebp-111Ah] BYREF
  CHAR v100[256]; // [esp+3500h] [ebp-101Ah] BYREF
  CHAR v101[256]; // [esp+3600h] [ebp-F1Ah] BYREF
  CHAR v102[256]; // [esp+3700h] [ebp-E1Ah] BYREF
  CHAR v103[256]; // [esp+3800h] [ebp-D1Ah] BYREF
  CHAR v104[256]; // [esp+3900h] [ebp-C1Ah] BYREF
  CHAR v105[256]; // [esp+3A00h] [ebp-B1Ah] BYREF
  CHAR v106[256]; // [esp+3B00h] [ebp-A1Ah] BYREF
  CHAR v107[256]; // [esp+3C00h] [ebp-91Ah] BYREF
  CHAR v108[256]; // [esp+3D00h] [ebp-81Ah] BYREF
  CHAR v109[256]; // [esp+3E00h] [ebp-71Ah] BYREF
  CHAR v110[256]; // [esp+3F00h] [ebp-61Ah] BYREF
  CHAR v111[256]; // [esp+4000h] [ebp-51Ah] BYREF
  CHAR v112[256]; // [esp+4100h] [ebp-41Ah] BYREF
  CHAR v113[256]; // [esp+4200h] [ebp-31Ah] BYREF
  CHAR v114[256]; // [esp+4300h] [ebp-21Ah] BYREF
  CHAR v115[256]; // [esp+4400h] [ebp-11Ah] BYREF
  struct _SYSTEMTIME SystemTime; // [esp+4500h] [ebp-1Ah] BYREF
  int v117; // [esp+4510h] [ebp-Ah] BYREF
  int v118; // [esp+4514h] [ebp-6h] BYREF
  int v119; // [esp+4518h] [ebp-2h] BYREF
  int v120; // [esp+451Ch] [ebp+2h] BYREF
  int v121; // [esp+4520h] [ebp+6h] BYREF
  int v122; // [esp+4524h] [ebp+Ah] BYREF
  int v123; // [esp+4528h] [ebp+Eh] BYREF
  int v124; // [esp+452Ch] [ebp+12h] BYREF
  int v125; // [esp+4530h] [ebp+16h] BYREF
  int v126; // [esp+4534h] [ebp+1Ah] BYREF
  int v127; // [esp+4538h] [ebp+1Eh] BYREF
  int v128; // [esp+453Ch] [ebp+22h] BYREF
  int v129; // [esp+4540h] [ebp+26h] BYREF
  int v130; // [esp+4544h] [ebp+2Ah] BYREF
  int v131; // [esp+4548h] [ebp+2Eh] BYREF
  int v132; // [esp+454Ch] [ebp+32h] BYREF
  int v133; // [esp+4550h] [ebp+36h] BYREF
  int v134; // [esp+4554h] [ebp+3Ah] BYREF
  int v135; // [esp+4558h] [ebp+3Eh] BYREF
  int i; // [esp+455Ch] [ebp+42h]
  int v137; // [esp+4560h] [ebp+46h] BYREF
  int v138; // [esp+4564h] [ebp+4Ah] BYREF
  int v139; // [esp+4568h] [ebp+4Eh] BYREF
  int v140; // [esp+456Ch] [ebp+52h] BYREF
  int v141; // [esp+4570h] [ebp+56h] BYREF
  int v142; // [esp+4574h] [ebp+5Ah] BYREF
  int v143; // [esp+4578h] [ebp+5Eh] BYREF
  int v144; // [esp+457Ch] [ebp+62h] BYREF
  int v145; // [esp+4580h] [ebp+66h] BYREF
  int v146; // [esp+4584h] [ebp+6Ah] BYREF
  int v147; // [esp+4588h] [ebp+6Eh] BYREF
  int v148; // [esp+458Ch] [ebp+72h] BYREF
  int v149; // [esp+4590h] [ebp+76h] BYREF
  int v150; // [esp+4594h] [ebp+7Ah] BYREF
  int v151; // [esp+4598h] [ebp+7Eh] BYREF

  if ( dword_7C4CF8 != 0 )
  {
    v0 = FileName;
    v1 = (CHAR *)sub_4385D0();
    do
    {
      v2 = *v1;
      *v0 = *v1;
      if ( v2 == 0 )
        break;
      v3 = v1[1];
      v1 += 2;
      v0[1] = v3;
      v0 += 2;
    }
    while ( v3 != 0 );
  }
  else
  {
    v4 = FileName;
    v5 = (CHAR *)sub_4385D0();
    do
    {
      v6 = *v5;
      *v4 = *v5;
      if ( v6 == 0 )
        break;
      v7 = v5[1];
      v5 += 2;
      v4[1] = v7;
      v4 += 2;
    }
    while ( v7 != 0 );
  }
  if ( GetPrivateProfileStringA(::AppName, KeyName, &Default, ReturnedString, 0x100u, FileName) != 0 )
    sscanf_(ReturnedString, "%d", &dword_7C84A0);
  if ( GetPrivateProfileStringA(aStrip_0, aHrzmirror, &byte_598EF0, v54, 0x100u, FileName) != 0 )
    sscanf_(v54, "%d", &dword_7C84A4);
  if ( GetPrivateProfileStringA(aStrip_1, aHrzhaspmx, &byte_598F04, v56, 0x100u, FileName) != 0 )
    sscanf_(v56, "%d", &dword_7C84A8);
  if ( GetPrivateProfileStringA(aStrip_2, aHrzbottomyoff, &byte_598F18, v58, 0x100u, FileName) != 0 )
    sscanf_(v58, "%f", &flt_7C84AC);
  if ( GetPrivateProfileStringA(aStrip_3, aHrzgouraudheig, &byte_598F30, v60, 0x100u, FileName) != 0 )
    sscanf_(v60, "%f", &flt_7C84B0);
  if ( GetPrivateProfileStringA(aStrip_4, aHrzgouraudmidd, &byte_598F4B, v62, 0x100u, FileName) != 0 )
    sscanf_(v62, "%f", &flt_7C84B4);
  if ( GetPrivateProfileStringA(aStrip_5, aHrzpmxtop, &byte_598F66, v64, 0x100u, FileName) != 0 )
    sscanf_(v64, "%f", &flt_7C84B8);
  if ( GetPrivateProfileStringA(aStrip_6, aHrzpmxbottom, &byte_598F7A, v66, 0x100u, FileName) != 0 )
    sscanf_(v66, "%f", &flt_7C84BC);
  if ( GetPrivateProfileStringA(aStrip_7, aHrzsuncolor, &byte_598F91, v68, 0x100u, FileName) != 0 )
  {
    v120 = (unsigned __int8)byte_7C84C2;
    v126 = (unsigned __int8)byte_7C84C1;
    v122 = (unsigned __int8)byte_7C84C0;
    sscanf_(v68, "[%d,%d,%d]", &v120, &v126, &v122);
    byte_7C84C2 = v120;
    byte_7C84C1 = v126;
    byte_7C84C0 = v122;
  }
  if ( GetPrivateProfileStringA(aStrip_8, aHrzoppositesun, &byte_598FAF, v76, 0x100u, FileName) != 0 )
  {
    v127 = (unsigned __int8)byte_7C84C6;
    v118 = (unsigned __int8)byte_7C84C5;
    v119 = (unsigned __int8)byte_7C84C4;
    sscanf_(v76, "[%d,%d,%d]", &v127, &v118, &v119);
    byte_7C84C6 = v127;
    byte_7C84C5 = v118;
    byte_7C84C4 = v119;
  }
  if ( GetPrivateProfileStringA(aStrip_9, aHrzearthtopcol, &byte_598FD5, v84, 0x100u, FileName) != 0 )
  {
    v140 = BYTE2(dword_7C8510);
    v123 = BYTE1(dword_7C8510);
    v130 = (unsigned __int8)dword_7C8510;
    sscanf_(v84, "[%d,%d,%d]", &v140, &v123, &v130);
    BYTE2(dword_7C8510) = v140;
    BYTE1(dword_7C8510) = v123;
    LOBYTE(dword_7C8510) = v130;
  }
  if ( GetPrivateProfileStringA(aStrip_10, aHrzearthbotcol, &byte_598FF8, v48, 0x100u, FileName) != 0 )
  {
    v141 = BYTE2(dword_7C8514);
    v124 = BYTE1(dword_7C8514);
    v117 = (unsigned __int8)dword_7C8514;
    sscanf_(v48, "[%d,%d,%d]", &v141, &v124, &v117);
    BYTE2(dword_7C8514) = v141;
    BYTE1(dword_7C8514) = v124;
    LOBYTE(dword_7C8514) = v117;
  }
  if ( GetPrivateProfileStringA(aStrip_11, aHrzskytopcolor, &byte_59901B, v100, 0x100u, FileName) != 0 )
  {
    v142 = BYTE2(dword_7C84C8);
    v131 = BYTE1(dword_7C84C8);
    v121 = (unsigned __int8)dword_7C84C8;
    sscanf_(v100, "[%d,%d,%d]", &v142, &v131, &v121);
    BYTE2(dword_7C84C8) = v142;
    BYTE1(dword_7C84C8) = v131;
    LOBYTE(dword_7C84C8) = v121;
  }
  if ( GetPrivateProfileStringA(aStrip_12, aHrzfradius, &byte_59903C, v102, 0x100u, FileName) != 0 )
    sscanf_(v102, "%f", &flt_7C8518);
  if ( GetPrivateProfileStringA(aStrip_13, aHrzangle, &byte_599051, v110, 0x100u, FileName) != 0 )
    sscanf_(v110, "%f", &flt_7C857C);
  __asm { fld     ds:flt_7C857C }
  __asm { fstp    ds:flt_7C8AAC }
  dword_7C8AB0 = 1040187392;
  if ( GetPrivateProfileStringA(aClouds, aCloudtype, &byte_599064, v108, 0x100u, FileName) != 0 )
    sscanf_(v108, "%d", &dword_7C8580);
  if ( GetPrivateProfileStringA(aClouds_0, aCloudbright, &byte_599079, v92, 0x100u, FileName) != 0 )
    sscanf_(v92, "%d", &dword_7C8584);
  if ( GetPrivateProfileStringA(aClouds_1, aCloudvariance, &byte_599090, v94, 0x100u, FileName) != 0 )
    sscanf_(v94, "%d", &dword_7C858C);
  if ( GetPrivateProfileStringA(aClouds_2, aCloudnimbus, &byte_5990A9, v74, 0x100u, FileName) != 0 )
    sscanf_(v74, "%f", &flt_7C8588);
  if ( GetPrivateProfileStringA(aClouds_3, aCloudfog, &byte_5990C0, v98, 0x100u, FileName) != 0 )
    sscanf_(v98, "%d", &dword_7C8590);
  if ( GetPrivateProfileStringA(aClouds_4, aCloudvisualhei, &byte_5990D4, v78, 0x100u, FileName) != 0 )
    sscanf_(v78, "%d", &dword_7C8594);
  if ( GetPrivateProfileStringA(aClouds_5, aWindspeed, &byte_5990F1, v80, 0x100u, FileName) != 0 )
    sscanf_(v80, "%d", &dword_7C85D8);
  if ( GetPrivateProfileStringA(aClouds_6, aWinddir, &byte_599106, v82, 0x100u, FileName) != 0 )
    sscanf_(v82, "%d", &dword_7C85DC);
  if ( GetPrivateProfileStringA(aClouds_7, aCloudyoffset, &byte_599119, v106, 0x100u, FileName) != 0 )
    sscanf_(v106, "%f", &flt_7C85B8);
  if ( GetPrivateProfileStringA(aClouds_8, aCloudheight, &byte_599131, v86, 0x100u, FileName) != 0 )
    sscanf_(v86, "%f", &flt_7C85BC);
  if ( GetPrivateProfileStringA(aClouds_9, aClouduscale, &byte_599148, v88, 0x100u, FileName) != 0 )
    sscanf_(v88, "%f", &flt_7C85D0);
  if ( GetPrivateProfileStringA(aClouds_10, aCloudvscale, &byte_59915F, v47, 0x100u, FileName) != 0 )
    sscanf_(v47, "%f", &flt_7C85D4);
  if ( dword_7C8580 >= 0 )
  {
    if ( dword_7C8580 <= 2 )
      v8 = dword_7C8580;
    else
      v8 = 2;
  }
  else
  {
    v8 = 0;
  }
  dword_7C8580 = v8;
  if ( dword_7C8584 >= 0 )
  {
    if ( dword_7C8584 <= 255 )
      v9 = dword_7C8584;
    else
      v9 = 255;
  }
  else
  {
    v9 = 0;
  }
  dword_7C8584 = v9;
  if ( dword_7C858C >= 0 )
  {
    if ( v9 >= dword_7C858C )
      v9 = dword_7C858C;
  }
  else
  {
    v9 = 0;
  }
  __asm
  {
    fld1
    fldz
  }
  dword_7C858C = v9;
  __asm
  {
    fld     ds:flt_7C8588
    fcom    st(1)
    fnstsw  ax
  }
  if ( (_AX & 0x100) != 0 )
  {
    __asm { fxch    st(1) }
  }
  else
  {
    __asm
    {
      fcom    st(2)
      fnstsw  ax
    }
    if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
      __asm { fxch    st(2) }
  }
  __asm
  {
    ffree   st(1)
    ffree   st(2)
  }
  __asm { fstp    ds:flt_7C8588 }
  if ( dword_7C8590 >= 0 )
  {
    if ( dword_7C8590 <= 1 )
      v12 = dword_7C8590;
    else
      v12 = 1;
  }
  else
  {
    v12 = 0;
  }
  dword_7C8590 = v12;
  if ( dword_7C8594 <= 0 )
    v13 = 0;
  else
    v13 = dword_7C8594;
  dword_7C8594 = v13;
  if ( dword_7C85D8 <= 0 )
    v14 = 0;
  else
    v14 = dword_7C85D8;
  dword_7C85D8 = v14;
  if ( dword_7C85DC >= 0 )
  {
    if ( dword_7C85DC <= 360 )
      v15 = dword_7C85DC;
    else
      v15 = 360;
  }
  else
  {
    v15 = 0;
  }
  dword_7C85DC = v15;
  if ( GetPrivateProfileStringA(aLightning, aLightningchanc, &byte_599176, v50, 0x100u, FileName) != 0 )
    sscanf_(v50, "%d", &dword_7C85E0);
  if ( GetPrivateProfileStringA(aLightning_0, aLightningoffti, &byte_599194, v95, 0x100u, FileName) != 0 )
    sscanf_(v95, "%d", &dword_7C85E4);
  if ( dword_7C85E0 >= 0 )
  {
    if ( dword_7C85E0 <= 100 )
      v16 = dword_7C85E0;
    else
      v16 = 100;
  }
  else
  {
    v16 = 0;
  }
  dword_7C85E0 = v16;
  if ( GetPrivateProfileStringA(aFog, aFogcolor, &byte_5991B4, v113, 0x100u, FileName) != 0 )
  {
    v150 = BYTE2(dword_7C85EC);
    v151 = BYTE1(dword_7C85EC);
    v125 = (unsigned __int8)dword_7C85EC;
    sscanf_(v113, "[%d,%d,%d]", &v150, &v151, &v125);
    BYTE2(dword_7C85EC) = v150;
    BYTE1(dword_7C85EC) = v151;
    LOBYTE(dword_7C85EC) = v125;
  }
  if ( GetPrivateProfileStringA(aFog_0, aFogdensity, &byte_5991CD, v103, 0x100u, FileName) != 0 )
    sscanf_(v103, "%d", &dword_7C85F0);
  if ( GetPrivateProfileStringA(aFog_1, aFoghorizon, &byte_5991E0, v111, 0x100u, FileName) != 0 )
    sscanf_(v111, "%f", &flt_7C85E8);
  if ( GetPrivateProfileStringA(aFog_2, aFognumregions, &byte_5991F3, v109, 0x100u, FileName) != 0 )
    sscanf_(v109, "%d", &dword_7C85F4);
  if ( dword_7C85F0 >= 0 )
  {
    if ( dword_7C85F0 <= 100 )
      v17 = dword_7C85F0;
    else
      v17 = 100;
  }
  else
  {
    v17 = 0;
  }
  __asm
  {
    fld1
    fldz
  }
  dword_7C85F0 = v17;
  __asm
  {
    fld     ds:flt_7C85E8
    fcom    st(1)
    fnstsw  ax
  }
  if ( (_AX & 0x100) != 0 )
  {
    __asm { fxch    st(1) }
  }
  else
  {
    __asm
    {
      fcom    st(2)
      fnstsw  ax
    }
    if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
      __asm { fxch    st(2) }
  }
  __asm
  {
    ffree   st(1)
    ffree   st(2)
  }
  __asm { fstp    ds:flt_7C85E8 }
  if ( dword_7C85F4 >= 0 )
  {
    if ( dword_7C85F4 <= 31 )
      v20 = dword_7C85F4;
    else
      v20 = 31;
  }
  else
  {
    v20 = 0;
  }
  dword_7C85F4 = v20;
  if ( v20 != 0 )
  {
    for ( i = 0; i < dword_7C85F4; ++i )
    {
      sprintf_(AppName, "fog region %d", i);
      if ( GetPrivateProfileStringA(AppName, aStartslice, &byte_599217, v72, 0x100u, FileName) != 0 )
        sscanf_(v72, "%d", &byte_7C85F8[36 * i + 24]);
      if ( GetPrivateProfileStringA(AppName, aSColor, &byte_599226, v77, 0x100u, FileName) != 0 )
      {
        v135 = (unsigned __int8)byte_7C85FA[36 * i];
        v128 = (unsigned __int8)byte_7C85F9[36 * i];
        v129 = (unsigned __int8)byte_7C85F8[36 * i];
        sscanf_(v77, "[%d,%d,%d]", &v135, &v128, &v129);
        byte_7C85FA[36 * i] = v135;
        byte_7C85F9[36 * i] = v128;
        byte_7C85F8[36 * i] = v129;
      }
      if ( GetPrivateProfileStringA(AppName, aSDensity, &byte_59923A, v90, 0x100u, FileName) != 0 )
        sscanf_(v90, "%d", &byte_7C85F8[36 * i + 12]);
      if ( dword_7C8610[9 * i] >= 0 )
      {
        v21 = dword_65A9D0 - 1;
        if ( dword_65A9D0 - 1 >= dword_7C8610[9 * i] )
          v21 = dword_7C8610[9 * i];
        v22 = v21;
      }
      else
      {
        v22 = 0;
      }
      dword_7C8610[9 * i] = v22;
      if ( dword_7C8604[9 * i] >= 0 )
      {
        if ( dword_7C8604[9 * i] <= 100 )
          v24 = dword_7C8604[9 * i];
        else
          v24 = 100;
        v23 = v24;
      }
      else
      {
        v23 = 0;
      }
      dword_7C8604[9 * i] = v23;
      if ( GetPrivateProfileStringA(AppName, aCenterslice, &byte_599248, v104, 0x100u, FileName) != 0 )
        sscanf_(v104, "%d", &byte_7C85F8[36 * i + 28]);
      if ( GetPrivateProfileStringA(AppName, aCColor, &byte_599258, v112, 0x100u, FileName) != 0 )
      {
        v132 = (unsigned __int8)byte_7C85FE[36 * i];
        v133 = (unsigned __int8)byte_7C85FD[36 * i];
        v134 = (unsigned __int8)byte_7C85FC[36 * i];
        sscanf_(v112, "[%d,%d,%d]", &v132, &v133, &v134);
        byte_7C85FE[36 * i] = v132;
        byte_7C85FD[36 * i] = v133;
        byte_7C85FC[36 * i] = v134;
      }
      if ( GetPrivateProfileStringA(AppName, aCDensity, &byte_59926C, v79, 0x100u, FileName) != 0 )
        sscanf_(v79, "%d", &byte_7C85F8[36 * i + 16]);
      if ( dword_7C8614[9 * i] >= dword_7C8610[9 * i] )
      {
        if ( dword_65A9D0 - 1 >= dword_7C8614[9 * i] )
          v26 = dword_7C8614[9 * i];
        else
          v26 = dword_65A9D0 - 1;
        v25 = v26;
      }
      else
      {
        v25 = dword_7C8610[9 * i];
      }
      dword_7C8614[9 * i] = v25;
      if ( dword_7C8608[9 * i] >= 0 )
      {
        if ( dword_7C8608[9 * i] <= 100 )
          v28 = dword_7C8608[9 * i];
        else
          v28 = 100;
        v27 = v28;
      }
      else
      {
        v27 = 0;
      }
      dword_7C8608[9 * i] = v27;
      if ( GetPrivateProfileStringA(AppName, aEndslice, &byte_59927A, v49, 0x100u, FileName) != 0 )
        sscanf_(v49, "%d", &byte_7C85F8[36 * i + 32]);
      if ( GetPrivateProfileStringA(AppName, aEColor, &byte_599287, v96, 0x100u, FileName) != 0 )
      {
        v137 = (unsigned __int8)byte_7C8602[36 * i];
        v138 = (unsigned __int8)byte_7C8601[36 * i];
        v139 = (unsigned __int8)byte_7C8600[36 * i];
        sscanf_(v96, "[%d,%d,%d]", &v137, &v138, &v139);
        byte_7C8602[36 * i] = v137;
        byte_7C8601[36 * i] = v138;
        byte_7C8600[36 * i] = v139;
      }
      if ( GetPrivateProfileStringA(AppName, aEDensity, &byte_59929B, v67, 0x100u, FileName) != 0 )
        sscanf_(v67, "%d", &byte_7C85F8[36 * i + 20]);
      if ( dword_7C8618[9 * i] >= dword_7C8614[9 * i] )
      {
        v30 = dword_65A9D0 - 1;
        if ( dword_65A9D0 - 1 >= dword_7C8618[9 * i] )
          v30 = dword_7C8618[9 * i];
        v29 = v30;
      }
      else
      {
        v29 = dword_7C8614[9 * i];
      }
      dword_7C8618[9 * i] = v29;
      if ( dword_7C860C[9 * i] >= 0 )
      {
        if ( dword_7C860C[9 * i] <= 100 )
          v32 = dword_7C860C[9 * i];
        else
          v32 = 100;
        v31 = v32;
      }
      else
      {
        v31 = 0;
      }
      dword_7C860C[9 * i] = v31;
    }
  }
  if ( GetPrivateProfileStringA(aWeather, aType, &byte_5992A9, v81, 0x100u, FileName) != 0 )
    sscanf_(v81, "%d", &dword_8B1BA8);
  if ( GetPrivateProfileStringA(aWeather_0, aStartslice_0, &byte_5992BA, v83, 0x100u, FileName) != 0 )
    sscanf_(v83, "%d", &dword_8B1BB0);
  if ( GetPrivateProfileStringA(aWeather_1, aEndslice_0, &byte_5992D1, v85, 0x100u, FileName) != 0 )
    sscanf_(v85, "%d", &dword_8B1BB4);
  if ( GetPrivateProfileStringA(aWeather_2, aFade, &byte_5992E6, v87, 0x100u, FileName) != 0 )
    sscanf_(v87, "%d", &word_8B1BB8);
  if ( GetPrivateProfileStringA(aWeather_3, aStaytimeon, &byte_5992F7, v89, 0x100u, FileName) != 0 )
    sscanf_(v89, "%d", &dword_8B1BBC);
  if ( GetPrivateProfileStringA(aWeather_4, aFadetimeoff, &byte_59930E, v69, 0x100u, FileName) != 0 )
    sscanf_(v69, "%d", &dword_8B1BC0);
  if ( GetPrivateProfileStringA(aWeather_5, aStaytimeoff, &byte_599326, v71, 0x100u, FileName) != 0 )
    sscanf_(v71, "%d", &dword_8B1BC4);
  if ( GetPrivateProfileStringA(aWeather_6, aFadetimeon, &byte_59933E, v73, 0x100u, FileName) != 0 )
    sscanf_(v73, "%d", &dword_8B1BC8);
  if ( GetPrivateProfileStringA(aWeather_7, aDenstiy, &byte_599355, v97, 0x100u, FileName) != 0 )
    sscanf_(v97, "%d", &dword_8B1BAC);
  if ( dword_8B1BA8 >= 0 )
  {
    if ( dword_8B1BA8 <= 2 )
      v33 = dword_8B1BA8;
    else
      v33 = 2;
  }
  else
  {
    v33 = 0;
  }
  dword_8B1BA8 = v33;
  if ( dword_8B1BB0 >= 0 )
  {
    v34 = dword_65A9D0 - 1;
    if ( dword_65A9D0 - 1 >= dword_8B1BB0 )
      v34 = dword_8B1BB0;
  }
  else
  {
    v34 = 0;
  }
  dword_8B1BB0 = v34;
  if ( dword_8B1BB4 >= 0 )
  {
    v35 = dword_65A9D0 - 1;
    if ( dword_65A9D0 - 1 >= dword_8B1BB4 )
      v35 = dword_8B1BB4;
  }
  else
  {
    v35 = 0;
  }
  dword_8B1BB4 = v35;
  if ( dword_8B1BAC >= 0 )
  {
    if ( dword_8B1BAC <= 100 )
      v36 = dword_8B1BAC;
    else
      v36 = 100;
  }
  else
  {
    v36 = 0;
  }
  dword_8B1BAC = v36;
  if ( GetPrivateProfileStringA(aLight, aAmbientred, &byte_599369, v99, 0x100u, FileName) != 0 )
    sscanf_(v99, "%d", &dword_5BA2F0);
  if ( GetPrivateProfileStringA(aLight_0, aAmbientgreen, &byte_59937E, v101, 0x100u, FileName) != 0 )
    sscanf_(v101, "%d", &dword_5BA2F4);
  if ( GetPrivateProfileStringA(aLight_1, aAmbientblue, &byte_599395, v91, 0x100u, FileName) != 0 )
    sscanf_(v91, "%d", &dword_5BA2F8);
  if ( GetPrivateProfileStringA(aLight_2, aLighttheta, &byte_5993AB, v93, 0x100u, FileName) != 0 )
    sscanf_(v93, "%f", &flt_7C8AAC);
  if ( GetPrivateProfileStringA(aLight_3, aLightrho, &byte_5993C0, v107, 0x100u, FileName) != 0 )
    sscanf_(v107, "%f", &dword_7C8AB0);
  if ( GetPrivateProfileStringA(aLight_4, aCarshadow, &byte_5993D3, v65, 0x100u, FileName) != 0 )
  {
    v143 = HIBYTE(dword_5BEC68);
    v144 = BYTE2(dword_5BEC68);
    v145 = BYTE1(dword_5BEC68);
    v146 = (unsigned __int8)dword_5BEC68;
    sscanf_(v65, "[%d,%d,%d,%d]", &v143, &v144, &v145, &v146);
    HIBYTE(dword_5BEC68) = v143;
    BYTE2(dword_5BEC68) = v144;
    BYTE1(dword_5BEC68) = v145;
    LOBYTE(dword_5BEC68) = v146;
  }
  if ( dword_5BA2F0 >= 0 )
  {
    if ( dword_5BA2F0 <= 200 )
      v37 = dword_5BA2F0;
    else
      v37 = 200;
  }
  else
  {
    v37 = 0;
  }
  dword_5BA2F0 = v37;
  v38 = dword_5BA2F4;
  if ( dword_5BA2F4 >= 0 )
  {
    if ( dword_5BA2F4 > 200 )
      v38 = 200;
  }
  else
  {
    v38 = 0;
  }
  dword_5BA2F4 = v38;
  if ( dword_5BA2F8 >= 0 )
  {
    if ( dword_5BA2F8 <= 200 )
      v39 = dword_5BA2F8;
    else
      v39 = 200;
  }
  else
  {
    v39 = 0;
  }
  __asm
  {
    fld     flt_5994C3
    fldz
  }
  dword_5BA2F8 = v39;
  __asm
  {
    fld     ds:dword_7C8AB0
    fcom    st(1)
    fnstsw  ax
  }
  if ( (_AX & 0x100) != 0 )
  {
    __asm { fxch    st(1) }
  }
  else
  {
    __asm
    {
      fcom    st(2)
      fnstsw  ax
    }
    if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
      __asm { fxch    st(2) }
  }
  __asm
  {
    ffree   st(1)
    ffree   st(2)
  }
  __asm { fstp    ds:dword_7C8AB0 }
  if ( GetPrivateProfileStringA(aSpecial, aMeteor, &byte_5993F2, v75, 0x100u, FileName) != 0 )
    sscanf_(v75, "%d", &dword_7C8ABC);
  if ( GetPrivateProfileStringA(aSpecial_0, aFlare, &byte_599405, v115, 0x100u, FileName) != 0 )
  {
    v147 = BYTE2(dword_7C8AC0);
    v148 = BYTE1(dword_7C8AC0);
    v149 = (unsigned __int8)dword_7C8AC0;
    sscanf_(v115, "[%d,%d,%d]", &v147, &v148, &v149);
    BYTE2(dword_7C8AC0) = v147;
    BYTE1(dword_7C8AC0) = v148;
    LOBYTE(dword_7C8AC0) = v149;
  }
  if ( GetPrivateProfileStringA(aSpecial_1, aFireworks, &byte_59941F, v105, 0x100u, FileName) != 0 )
    sscanf_(v105, "%d", &dword_7C8AB4);
  if ( GetPrivateProfileStringA(aSpecial_2, aFireworksangle, &byte_599435, v114, 0x100u, FileName) != 0 )
    sscanf_(v114, "%f", &flt_7C8AB8);
  GetLocalTime(&SystemTime);
  if ( dword_7C4CF8 != 0 && dword_7C4CFC == 0 )
  {
    if ( SystemTime.wMonth == 12 && SystemTime.wDay == 31 )
      dword_7C8AB4 = 15;
    if ( dword_7C3C10 == 0 )
    {
      if ( SystemTime.wMonth == 7 && SystemTime.wDay == 4 )
        dword_7C8AB4 = 15;
      if ( SystemTime.wMonth == 7 && SystemTime.wDay == 1 )
        dword_7C8AB4 = 15;
    }
    if ( dword_7C4CE4 == 4 && SystemTime.wMonth == 7 && SystemTime.wDay == 14 )
      dword_7C8AB4 = 15;
    if ( dword_7C4CE4 == 5 && SystemTime.wMonth == 5 && SystemTime.wDay == 1 )
      dword_7C8AB4 = 15;
    if ( dword_7C4CE4 == 1 && SystemTime.wMonth == 10 && SystemTime.wDay == 1 )
      dword_7C8AB4 = 15;
    if ( dword_7C3C10 == 3 )
    {
      if ( SystemTime.wMonth == 9 && SystemTime.wDay == 24 )
        dword_7C8AB4 = 15;
      if ( SystemTime.wMonth == 5 && SystemTime.wDay == 5 )
        dword_7C8AB4 = 15;
    }
    if ( dword_7C3C10 == 5 && SystemTime.wMonth == 6 && SystemTime.wDay == 21 )
      dword_7C8AB4 = 15;
  }
  if ( dword_7C8ABC >= 0 )
  {
    if ( dword_7C8ABC <= 100 )
      v42 = dword_7C8ABC;
    else
      v42 = 100;
  }
  else
  {
    v42 = 0;
  }
  dword_7C8ABC = v42;
  if ( dword_7C8AB4 <= 0 )
    v43 = 0;
  else
    v43 = dword_7C8AB4;
  __asm
  {
    fld1
    fldz
  }
  dword_7C8AB4 = v43;
  __asm
  {
    fld     ds:flt_7C8AB8
    fcom    st(1)
    fnstsw  ax
  }
  if ( (_AX & 0x100) != 0 )
  {
    __asm { fxch    st(1) }
  }
  else
  {
    __asm
    {
      fcom    st(2)
      fnstsw  ax
    }
    if ( (_AX & 0x100) == 0 && (_AX & 0x4000) == 0 )
      __asm { fxch    st(2) }
  }
  __asm
  {
    ffree   st(1)
    ffree   st(2)
  }
  __asm { fstp    ds:flt_7C8AB8 }
  if ( GetPrivateProfileStringA(aSun, aHassun, &byte_599450, v51, 0x100u, FileName) != 0 )
    sscanf_(v51, "%d", &dword_7C8A78);
  if ( GetPrivateProfileStringA(aSun_0, aAngletheta, &byte_59945F, v53, 0x100u, FileName) != 0 )
    sscanf_(v53, "%f", &flt_7C8AA4);
  if ( GetPrivateProfileStringA(aSun_1, aAnglerho, &byte_599472, v55, 0x100u, FileName) != 0 )
    sscanf_(v55, "%f", &flt_7C8AA8);
  if ( GetPrivateProfileStringA(aSun_2, aRadius, &byte_599483, v57, 0x100u, FileName) != 0 )
    sscanf_(v57, "%f", &flt_7C8A94);
  if ( GetPrivateProfileStringA(aSun_3, aRotates, &byte_599492, v59, 0x100u, FileName) != 0 )
    sscanf_(v59, "%d", &dword_7C8A98);
  if ( GetPrivateProfileStringA(aSun_4, aAdditive, &byte_5994A2, v61, 0x100u, FileName) != 0 )
    sscanf_(v61, "%d", &dword_7C8A9C);
  if ( GetPrivateProfileStringA(aSun_5, aInfront, &byte_5994B3, v63, 0x100u, FileName) != 0 )
    sscanf_(v63, "%d", &dword_7C8AA0);
  return sub_4E1A40();
}
